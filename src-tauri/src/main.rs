#![cfg_attr(not(test), windows_subsystem = "windows")]
use anyhow::{bail, ensure, Context, Result};
use chrono::Local;
use notify::Watcher;
use regex::Regex;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    os::windows::io::AsRawHandle,
    path::{Component, Path, PathBuf},
    sync::{Mutex, OnceLock},
};
use tauri::Manager;
const FULL: &str = "汇总论文";
const CH: [&str; 7] = [
    "第一章",
    "第二章",
    "第三章",
    "第四章",
    "第五章",
    "第六章",
    "参考文献",
];
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
struct Asset {
    path: String,
    key: String,
    time: u64,
    size: u64,
    missing: bool,
    home: String,
}
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
struct Version {
    id: u64,
    name: String,
    kind: String,
    chapter: String,
    num: u64,
    note: String,
    star: bool,
    current: bool,
    status: String,
    files: Vec<Asset>,
    used: i64,
    preferred: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
struct Library {
    versions: Vec<Version>,
    next: u64,
    initialized: bool,
    no_open: bool,
    no_watch: bool,
    dirty: bool,
}
struct Store {
    base: PathBuf,
    root: PathBuf,
    db: Connection,
    lib: Library,
    _lock: File,
}
fn text(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}
fn filename(s: &str) -> &str {
    s.rsplit('/').next().unwrap_or(s)
}
fn ext(s: &str) -> String {
    s.rsplit_once('.')
        .map(|x| x.1.to_ascii_lowercase())
        .unwrap_or_default()
}
fn figure(s: &str) -> bool {
    matches!(ext(s).as_str(), "svg" | "png" | "vsdx" | "jpeg" | "jpg")
}
fn accepted(s: &str) -> bool {
    !filename(s).starts_with('~')
        && (figure(s) || matches!(ext(s).as_str(), "doc" | "docx" | "pdf" | "md"))
}
fn safe(p: &Path) -> Result<()> {
    let m = fs::symlink_metadata(p)?;
    ensure!(
        m.file_attributes() & 0x400 == 0,
        "跳过链接或重解析点 {}",
        p.display()
    );
    Ok(())
}
fn check(root: &Path, s: &str) -> Result<PathBuf> {
    safe(root)?;
    ensure!(
        !s.is_empty() && !s.contains(':') && !s.contains('\\'),
        "路径无效"
    );
    let mut p = root.to_owned();
    for c in Path::new(s).components() {
        ensure!(matches!(c, Component::Normal(_)), "路径越界");
        p.push(c);
        if p.try_exists()? {
            safe(&p)?
        }
    }
    Ok(p)
}
fn identity(p: &Path) -> String {
    use windows_sys::Win32::Storage::FileSystem::*;
    let Ok(f) = OpenOptions::new().access_mode(0).share_mode(7).open(p) else {
        return String::new();
    };
    unsafe {
        let mut info: BY_HANDLE_FILE_INFORMATION = std::mem::zeroed();
        if GetFileInformationByHandle(f.as_raw_handle() as _, &mut info) == 0
            || info.nNumberOfLinks != 1
        {
            return String::new();
        }
        format!(
            "{}-{}-{}-{}-{}",
            info.dwVolumeSerialNumber,
            info.nFileIndexHigh,
            info.nFileIndexLow,
            info.ftCreationTime.dwHighDateTime,
            info.ftCreationTime.dwLowDateTime
        )
    }
}
fn read_asset(root: &Path, p: &Path) -> Result<Asset> {
    safe(p)?;
    let m = p.metadata()?;
    ensure!(m.is_file(), "不是普通文件");
    Ok(Asset {
        path: text(p.strip_prefix(root)?),
        key: identity(p),
        time: m.last_write_time().saturating_sub(116444736000000000) / 10000,
        size: m.len(),
        ..Default::default()
    })
}
fn walk(root: &Path, dir: &Path, all: bool, out: &mut Vec<PathBuf>) -> Result<()> {
    safe(dir)?;
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        safe(&p)?;
        let s = text(p.strip_prefix(root)?);
        if !all
            && (s.starts_with("99 ")
                || s.starts_with("04 ")
                || s.starts_with("05 ")
                || filename(&s).starts_with('.')
                || s.starts_with("01 汇总论文/审阅记录")
                || s.starts_with("01 汇总论文/PDF 预览"))
        {
            continue;
        }
        if p.is_dir() {
            walk(root, &p, all, out)?
        } else if all || accepted(&s) {
            out.push(p)
        }
    }
    Ok(())
}
fn rx<'a>(cell: &'a OnceLock<Regex>, pattern: &str) -> &'a Regex {
    cell.get_or_init(|| Regex::new(pattern).unwrap())
}
fn stem(p: &str) -> String {
    static END: OnceLock<Regex> = OnceLock::new();
    let s = filename(p).rsplit_once('.').map(|x| x.0).unwrap_or(p);
    rx(
        &END,
        r"(?i)([_ -]*(Visio|预览|可编辑版?|文字转曲版?|Word兼容))+$",
    )
    .replace(s, "")
    .to_string()
}
fn classify(p: &str) -> (String, String, String) {
    static FIG: OnceLock<Regex> = OnceLock::new();
    static VER: OnceLock<Regex> = OnceLock::new();
    let f = filename(p);
    let mut ch = CH
        .iter()
        .find(|c| p.contains(**c))
        .copied()
        .unwrap_or("")
        .to_string();
    let mut name = rx(&VER, r"(?i)([_ -]+v\d+| *- *副本.*)$")
        .replace(&stem(p), "")
        .to_string();
    let kind = if figure(p) {
        if let Some(m) = rx(&FIG, r"(?i)^(?:图|fig)\s*([1-6])[._-](\d+)").captures(f) {
            ch = CH[m[1].parse::<usize>().unwrap() - 1].into();
            name = format!("图{}.{}", &m[1], &m[2]);
        }
        "fig"
    } else if p.starts_with("01 汇总论文/单章排版副本/") {
        "doc"
    } else if p.starts_with("01 汇总论文/") || p.starts_with("90 归档文档/汇总论文/") {
        name = FULL.into();
        "full"
    } else {
        if !ch.is_empty() {
            name = ch.clone()
        }
        "doc"
    };
    (kind.into(), name, ch)
}
fn archived(p: &str) -> bool {
    p.starts_with("90 ")
        || p.contains("/归档")
        || p.contains("/历史版本/")
        || p.contains("/历史预览")
}
impl Library {
    fn idx(&self, id: u64) -> Result<usize> {
        self.versions
            .iter()
            .position(|v| v.id == id)
            .context("版本不存在，请刷新")
    }
    fn number(&self, kind: &str, name: &str) -> u64 {
        self.versions
            .iter()
            .filter(|v| v.kind == kind && v.name == name)
            .map(|v| v.num)
            .max()
            .unwrap_or(0)
            + 1
    }
    fn push(&mut self, mut v: Version) -> usize {
        self.next += 1;
        v.id = self.next;
        self.versions.push(v);
        self.versions.len() - 1
    }
    fn adopt(&mut self, i: usize) -> Result<()> {
        let v = &self.versions[i];
        ensure!(
            v.status == "active" && !v.files.iter().all(|a| a.missing),
            "无法采用此版本"
        );
        let (k, n) = (v.kind.clone(), v.name.clone());
        for (j, x) in self.versions.iter_mut().enumerate() {
            if x.kind == k && x.name == n {
                x.current = i == j
            }
        }
        Ok(())
    }
    fn scan(&mut self, root: &Path) -> Result<()> {
        let mut paths = vec![];
        walk(root, root, false, &mut paths)?;
        let mut known = HashMap::new();
        let mut keys = HashMap::new();
        for (i, v) in self.versions.iter_mut().enumerate() {
            for (j, f) in v.files.iter_mut().enumerate() {
                known.insert(f.path.clone(), (i, j));
                if !f.key.is_empty() {
                    keys.insert(f.key.clone(), (i, j));
                }
                f.missing = true;
            }
        }
        paths.sort_by_key(|p| {
            (
                !known.contains_key(&text(p.strip_prefix(root).unwrap())),
                p.clone(),
            )
        });
        let mut groups: HashMap<String, Vec<Asset>> = HashMap::new();
        for p in paths {
            let mut f = read_asset(root, &p)?;
            let hit = known
                .get(&f.path)
                .or_else(|| keys.get(&f.key))
                .copied()
                .filter(|&(i, j)| self.versions[i].files[j].missing);
            if let Some((i, j)) = hit {
                let v = &mut self.versions[i];
                let old = &v.files[j];
                f.home = old.home.clone();
                if v.preferred == old.path {
                    v.preferred = f.path.clone()
                }
                if old.path != f.path && v.status == "ignored" {
                    v.status = "pending".into()
                }
                v.files[j] = f;
                continue;
            }
            let key = if figure(&f.path) {
                format!("{}/{}", text(p.parent().unwrap()), stem(&f.path))
            } else {
                f.path.clone()
            };
            groups.entry(key).or_default().push(f)
        }
        self.versions.retain(|v| {
            !(matches!(v.status.as_str(), "pending" | "ignored")
                && v.files.iter().all(|f| f.missing))
        });
        let mut groups = groups.into_values().collect::<Vec<_>>();
        groups.sort_by_key(|g| (g.iter().map(|x| x.time).max(), g[0].path.clone()));
        for files in groups {
            let p = &files[0].path;
            let (kind, name, chapter) = classify(p);
            let status = if archived(p) {
                "archive"
            } else if self.initialized {
                "pending"
            } else {
                "active"
            };
            let num = if status == "pending" {
                0
            } else {
                self.number(&kind, &name)
            };
            let i = self.push(Version {
                kind,
                name,
                chapter,
                num,
                files,
                status: status.into(),
                ..Default::default()
            });
            if !self.initialized && status == "active" {
                self.adopt(i)?
            }
        }
        self.initialized = true;
        Ok(())
    }
}

fn clean(s: &str) -> Result<String> {
    let s = s.trim();
    ensure!(
        !s.is_empty()
            && s.chars().count() <= 90
            && !s.ends_with('.')
            && !s
                .chars()
                .any(|c| c.is_control() || "\\/:*?\"<>|".contains(c))
            && !s.starts_with(['~', '.']),
        "请输入有效名称，不能含路径符号"
    );
    Ok(s.into())
}
fn folder(kind: &str, ch: &str, name: &str) -> String {
    let c = if CH.contains(&ch) { ch } else { "其他" };
    match kind {
        "fig" => format!("03 论文插图/{c}"),
        "full" => "01 汇总论文".into(),
        _ if name == ch && CH.contains(&ch) => format!("02 论文章节/{ch}"),
        _ => "02 论文章节/其他文档".into(),
    }
}
fn copy_new(src: &Path, dst: &Path) -> Result<()> {
    safe(src)?;
    let mut s = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(src)
        .context("文件可能正被编辑，请保存并关闭后再试")?;
    let mut d = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(dst)
        .with_context(|| format!("无法创建 {}，请检查同名文件或权限", dst.display()))?;
    if let Err(e) = std::io::copy(&mut s, &mut d).and_then(|_| d.sync_all()) {
        drop(d);
        let _ = fs::remove_file(dst);
        return Err(e.into());
    }
    Ok(())
}
struct Change {
    src: PathBuf,
    dst: PathBuf,
    moving: bool,
}
fn transfer(
    root: &Path,
    src: &Path,
    rel: &str,
    moving: bool,
    log: &mut Vec<Change>,
) -> Result<Asset> {
    let dst = check(root, rel)?;
    safe(src)?;
    ensure!(!dst.try_exists()?, "目标文件已存在，未覆盖：{}", rel);
    fs::create_dir_all(dst.parent().unwrap())?;
    if moving {
        // Windows hard links retain file identity, and creation cannot overwrite another file.
        fs::hard_link(src, &dst).context("文件被占用或磁盘不支持安全移动")?;
        if let Err(e) = fs::remove_file(src) {
            let _ = fs::remove_file(&dst);
            return Err(e.into());
        }
    } else {
        copy_new(src, &dst)?
    }
    log.push(Change {
        src: src.into(),
        dst: dst.clone(),
        moving,
    });
    read_asset(root, &dst)
}
fn rollback(log: Vec<Change>) -> Result<()> {
    for x in log.into_iter().rev() {
        if x.moving {
            fs::hard_link(&x.dst, &x.src)?
        }
        fs::remove_file(x.dst)?
    }
    Ok(())
}
fn launch(p: &Path, show: bool) -> Result<()> {
    safe(p)?;
    let mut cmd = std::process::Command::new(
        PathBuf::from(std::env::var_os("WINDIR").context("Windows 目录不可用")?)
            .join("explorer.exe"),
    );
    if show {
        cmd.arg("/select,");
    } else {
        ensure!(p.is_dir() || accepted(&text(p)), "格式不支持")
    }
    cmd.arg(p).spawn()?;
    Ok(())
}
impl Store {
    fn open(base: PathBuf) -> Result<Self> {
        let root = base.join("大论文");
        ensure!(root.is_dir(), "请将 PaperTrack.exe 放在大论文文件夹旁");
        safe(&root)?;
        let state = base.join(".papertrack");
        fs::create_dir_all(&state)?;
        safe(&state)?;
        let lock = OpenOptions::new()
            .create(true)
            .write(true)
            .share_mode(0)
            .open(state.join("lock"))
            .context("已有窗口运行或目录不可写")?;
        let db = Connection::open(state.join("papertrack.db"))?;
        db.execute_batch("PRAGMA synchronous=FULL;CREATE TABLE IF NOT EXISTS library(id INTEGER PRIMARY KEY, data TEXT NOT NULL);")?;
        let raw: Option<String> = db
            .query_row("SELECT data FROM library WHERE id=1", [], |r| r.get(0))
            .optional()?;
        let mut lib: Library = match raw {
            Some(data) => serde_json::from_str(&data)?,
            None => Library::default(),
        };
        lib.scan(&root)?;
        let s = Self {
            base,
            root,
            db,
            lib,
            _lock: lock,
        };
        s.save()?;
        Ok(s)
    }
    fn save(&self) -> Result<()> {
        self.db.execute(
            "INSERT OR REPLACE INTO library VALUES (1,?1)",
            [serde_json::to_string(&self.lib)?],
        )?;
        Ok(())
    }
    fn backup(&self, restore: Option<&str>) -> Result<String> {
        let backups = self.base.join(".papertrack/backups");
        fs::create_dir_all(&backups)?;
        safe(&backups)?;
        let stamp = Local::now().format("%Y%m%d-%H%M%S-%3f").to_string();
        let (source, target) = if let Some(id) = restore {
            ensure!(
                id.chars().all(|c| c.is_ascii_digit() || c == '-'),
                "无效备份"
            );
            let src = backups.join(id);
            safe(&src)?;
            ensure!(src.join("完成").is_file(), "备份不完整");
            (src, self.base.join(format!("恢复副本-{stamp}")))
        } else {
            (self.base.clone(), backups.join(stamp))
        };
        fs::create_dir(&target)?;
        let from = source.join("大论文");
        let to = target.join("大论文");
        fs::create_dir(&to)?;
        fn tree(src: &Path, dst: &Path) -> Result<()> {
            safe(src)?;
            for e in fs::read_dir(src)? {
                let f = e?;
                let p = f.path();
                safe(&p)?;
                let q = dst.join(f.file_name());
                if p.is_dir() {
                    fs::create_dir(&q)?;
                    tree(&p, &q)?
                } else {
                    copy_new(&p, &q)?;
                    File::options()
                        .write(true)
                        .open(&q)?
                        .set_modified(p.metadata()?.modified()?)?
                }
            }
            Ok(())
        }
        tree(&from, &to)?;
        let state = target.join(".papertrack");
        fs::create_dir(&state)?;
        let db = state.join("papertrack.db");
        if restore.is_some() {
            copy_new(&source.join(".papertrack/papertrack.db"), &db)?;
            copy_new(&std::env::current_exe()?, &target.join("PaperTrack.exe"))?
        } else {
            self.db.backup(rusqlite::DatabaseName::Main, &db, None)?;
            fs::write(target.join("完成"), b"OK")?
        }
        Ok(text(&target))
    }
    fn state(&self) -> Value {
        let mut backups = vec![];
        if let Ok(d) = fs::read_dir(self.base.join(".papertrack/backups")) {
            for e in d.flatten() {
                if e.path().join("完成").is_file() {
                    backups.push(e.file_name().to_string_lossy().to_string())
                }
            }
        }
        backups.sort();
        backups.reverse();
        json!({"library":self.lib,"path":text(&self.root),"backups":backups})
    }
    fn run(&mut self, a: &Value, inputs: Vec<PathBuf>) -> Result<Value> {
        let op = a["op"].as_str().unwrap_or("");
        let id = a["id"].as_u64().unwrap_or(0);
        if op == "state" {
            return Ok(self.state());
        }
        if op == "backup" || op == "restore" {
            let src = if op == "restore" {
                Some(a["backup"].as_str().context("请选择备份")?)
            } else {
                None
            };
            return Ok(json!(self.backup(src)?));
        }
        if op == "folder" {
            let folder = match a["folder"].as_str() {
                Some("copy") => "01 汇总论文/单章排版副本",
                Some("archive") => "90 归档文档",
                _ => {
                    launch(&self.root, false)?;
                    return Ok(Value::Null);
                }
            };
            let p = check(&self.root, folder)?;
            fs::create_dir_all(&p)?;
            launch(&p, false)?;
            return Ok(Value::Null);
        }
        if matches!(op, "open" | "show" | "preview") {
            let i = self.lib.idx(id)?;
            let v = &self.lib.versions[i];
            let j = a["index"].as_u64().unwrap_or(0) as usize;
            let f = v.files.get(j).context("未找到文件")?;
            let p = check(&self.root, &f.path)?;
            if op == "preview" {
                ensure!(
                    matches!(ext(&f.path).as_str(), "png" | "jpg" | "jpeg" | "svg")
                        && p.metadata()?.len() < 25_000_000,
                    "暂无预览"
                );
                return Ok(json!(p.to_string_lossy()));
            }
            ensure!(op == "show" || v.current, "请先采用或从历史版本新建");
            launch(&p, op == "show")?;
            if op == "open" {
                self.lib.versions[i].used = Local::now().timestamp_millis();
                self.save()?
            }
            return Ok(Value::Null);
        }
        let prev = self.lib.clone();
        let mut log = vec![];
        let res = self.change(a, inputs, &mut log).and_then(|x| {
            self.save()?;
            Ok(x)
        });
        if res.is_err() {
            self.lib = prev;
            rollback(log).context("部分操作未能回退，请检查目录")?
        }
        res
    }
    fn change(&mut self, a: &Value, inputs: Vec<PathBuf>, log: &mut Vec<Change>) -> Result<Value> {
        let lib = &mut self.lib;
        let root = &self.root;
        let op = a["op"].as_str().context("操作缺失")?;
        let id = a["id"].as_u64().unwrap_or(0);
        let s = |k: &str| a[k].as_str().unwrap_or("");
        let yes = |k: &str| a[k].as_bool() == Some(true);
        match op {
            "scan" => lib.scan(root)?,
            "settings" => {
                if lib.no_watch && yes("watch") {
                    lib.dirty = true;
                }
                lib.no_watch = !yes("watch");
                lib.no_open = !yes("auto")
            }
            "archive" | "unarchive" => {
                let ids = a["ids"].as_array().context("请选择版本")?;
                for n in ids {
                    let i = lib.idx(n.as_u64().context("版本无效")?)?;
                    let v = &mut lib.versions[i];
                    let arch = op == "archive";
                    ensure!(
                        !v.current && v.status == if arch { "active" } else { "archive" },
                        "不能归档当前采用版，请先切换版本"
                    );
                    for f in &mut v.files {
                        let path = check(root, &f.path)?;
                        let mut target = if arch {
                            format!("90 归档文档/PaperTrack/{}/{}", v.id, filename(&f.path))
                        } else if !f.home.is_empty() {
                            f.home.clone()
                        } else {
                            format!(
                                "{}/{}",
                                folder(&v.kind, &v.chapter, &v.name),
                                filename(&f.path)
                            )
                        };
                        if !arch && f.home.is_empty() && check(root, &target)?.try_exists()? {
                            target = format!(
                                "{}/恢复版本-{}/{}",
                                folder(&v.kind, &v.chapter, &v.name),
                                v.id,
                                filename(&f.path)
                            );
                        }
                        ensure!(
                            f.key.is_empty() || identity(&path) == f.key,
                            "文件已变动，请重新扫描后再归档"
                        );
                        let mut new = transfer(root, &path, &target, true, log)?;
                        if v.preferred == f.path {
                            v.preferred = target
                        }
                        if arch {
                            new.home = f.path.clone()
                        }
                        *f = new;
                    }
                    v.status = if arch { "archive" } else { "active" }.into();
                }
            }
            "import" | "confirm" | "attach" => {
                let mut v = if op == "confirm" {
                    let i = lib.idx(id)?;
                    ensure!(lib.versions[i].status == "pending", "已处理");
                    lib.versions.remove(i)
                } else {
                    Version::default()
                };
                let attach = a["attach"].as_u64().unwrap_or(0);
                let base = if attach > 0 {
                    Some(lib.idx(attach)?)
                } else {
                    None
                };
                if let Some(i) = base {
                    let t = &lib.versions[i];
                    ensure!(
                        t.kind == "fig" && t.status == "active",
                        "仅可追加至未归档的插图"
                    );
                    v.name = t.name.clone();
                    v.kind = t.kind.clone();
                    v.chapter = t.chapter.clone()
                } else {
                    v.kind = s("kind").into();
                    ensure!(matches!(s("kind"), "doc" | "fig" | "full"), "请选择类型");
                    v.name = if v.kind == "full" {
                        FULL.into()
                    } else {
                        clean(s("name"))?
                    };
                    v.chapter = s("chapter").into()
                }
                if op != "confirm" {
                    ensure!(
                        !inputs.is_empty() && (v.kind == "fig" || inputs.len() == 1),
                        "请选择文件"
                    );
                    for p in inputs {
                        let fname = p.file_name().context("文件名无效")?.to_string_lossy();
                        ensure!(
                            accepted(&fname) && figure(&fname) == (v.kind == "fig"),
                            "文件格式不匹配"
                        );
                        let dir = if let Some(i) = base {
                            lib.versions[i].files[0]
                                .path
                                .rsplit_once('/')
                                .context("目录错误")?
                                .0
                                .into()
                        } else {
                            folder(&v.kind, &v.chapter, &v.name)
                        };
                        let target = format!("{dir}/{fname}");
                        v.files.push(transfer(root, &p, &target, false, log)?);
                    }
                }
                ensure!(
                    v.files
                        .iter()
                        .all(|f| figure(&f.path) == (v.kind == "fig") && !f.missing),
                    "文件已缺失或格式不匹配"
                );
                if let Some(i) = base {
                    lib.versions[i].files.extend(v.files);
                    return Ok(json!(lib.versions[i].id));
                }
                v.num = lib.number(&v.kind, &v.name);
                v.status = "active".into();
                let i = lib.push(v);
                if yes("use") || lib.versions[i].num == 1 {
                    lib.adopt(i)?
                }
                return Ok(json!(lib.versions[i].id));
            }
            _ => {
                let i = lib.idx(id)?;
                match op {
                    "adopt" => lib.adopt(i)?,
                    "star" => lib.versions[i].star = !lib.versions[i].star,
                    "note" => lib.versions[i].note = s("note").trim().into(),
                    "revisit" => {
                        ensure!(lib.versions[i].status == "ignored", "请选择已忽略文件");
                        lib.versions[i].status = "pending".into();
                    }
                    "ignore" => {
                        ensure!(lib.versions[i].status == "pending", "仅可忽略待确认文件");
                        lib.versions[i].status = "ignored".into()
                    }
                    "preferred" => {
                        let v = &mut lib.versions[i];
                        let f = v
                            .files
                            .get(a["index"].as_u64().context("请选择文件")? as usize)
                            .context("无效文件")?;
                        v.preferred = f.path.clone()
                    }
                    "rename" => {
                        let old = lib.versions[i].clone();
                        let name = clean(s("name"))?;
                        ensure!(
                            old.kind != "full" && lib.number(&old.kind, &name) == 1,
                            "名称已存在或无法修改"
                        );
                        for v in &mut lib.versions {
                            if v.kind == old.kind && v.name == old.name {
                                v.name = name.clone()
                            }
                        }
                    }
                    "new" => {
                        let mut v = lib.versions[i].clone();
                        ensure!(v.status == "active", "请先取消归档");
                        v.num = lib.number(&v.kind, &v.name);
                        v.star = false;
                        v.note = format!("基于 V{} 新建", lib.versions[i].num);
                        v.used = Local::now().timestamp_millis();
                        let mut counts = HashMap::new();
                        let label = clean(&v.name)?;
                        for f in &mut v.files {
                            let src = check(root, &f.path)?;
                            let suffix = ext(&f.path);
                            let count = counts.entry(suffix.clone()).or_insert(0);
                            *count += 1;
                            let tail = if *count > 1 {
                                format!("_{count}")
                            } else {
                                String::new()
                            };
                            let dir = f
                                .path
                                .rsplit_once('/')
                                .map(|x| x.0.to_string())
                                .unwrap_or_else(|| folder(&v.kind, &v.chapter, &label));
                            let target = format!("{dir}/{label}_V{}{tail}.{suffix}", v.num);
                            if v.preferred == f.path {
                                v.preferred = target.clone()
                            }
                            *f = transfer(root, &src, &target, false, log)?;
                        }
                        let j = lib.push(v);
                        lib.adopt(j)?;
                        return Ok(json!(lib.versions[j].id));
                    }
                    _ => bail!("未知操作"),
                }
            }
        }
        Ok(Value::Null)
    }
}

type Shared = Mutex<Store>;
#[tauri::command]
async fn api(app: tauri::AppHandle, a: Value) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Value> {
        let mut inputs = vec![];
        if matches!(a["op"].as_str(), Some("import" | "attach")) {
            let dialog = rfd::FileDialog::new();
            inputs = if a["kind"] == "fig" || a["op"] == "attach" {
                dialog
                    .add_filter("同版插图", &["png", "jpg", "jpeg", "svg", "vsdx"])
                    .pick_files()
                    .unwrap_or_default()
            } else {
                dialog
                    .add_filter("文档", &["docx", "doc", "md", "pdf"])
                    .pick_file()
                    .into_iter()
                    .collect()
            };
            if inputs.is_empty() {
                return Ok(Value::Null);
            }
        }
        let state = app.state::<Shared>();
        let mut store = state.lock().map_err(|_| anyhow::anyhow!("数据库忙"))?;
        if a["op"] == "poll" {
            if !store.lib.dirty || store.lib.no_watch {
                return Ok(Value::Null);
            }
            store.lib.dirty = false;
            if let Err(e) = store.run(&json!({"op":"scan"}), vec![]) {
                store.lib.dirty = true;
                return Err(e);
            }
            return Ok(store.state());
        }
        store.run(&a, inputs)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("{e:#}"))
}
#[tauri::command]
async fn preview(
    app: tauri::AppHandle,
    id: u64,
    index: usize,
) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<_> {
        let path = app
            .state::<Shared>()
            .lock()
            .unwrap()
            .run(&json!({"op":"preview","id":id,"index":index}), vec![])?;
        Ok(tauri::ipc::Response::new(fs::read(path.as_str().unwrap())?))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
fn boot() -> Result<()> {
    let base = std::env::current_exe()?.parent().unwrap().to_owned();
    let store = Store::open(base)?;
    let root = store.root.clone();
    tauri::Builder::default()
        .manage(Mutex::new(store))
        .setup(move |app| {
            let handle = app.handle().clone();
            let mut watcher =
                notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                    if let Ok(e) = event {
                        if e.kind.is_access() {
                            return;
                        }
                    }
                    if let Ok(mut s) = handle.state::<Shared>().lock() {
                        s.lib.dirty = true;
                    }
                })?;
            watcher.watch(&root, notify::RecursiveMode::Recursive)?;
            app.manage(watcher);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![api, preview])
        .run(tauri::generate_context!())?;
    Ok(())
}
fn main() {
    if let Err(e) = boot() {
        rfd::MessageDialog::new()
            .set_title("PaperTrack")
            .set_description(format!("{e:#}"))
            .show();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolated_roundtrip() -> Result<()> {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join(".build")
            .join(format!(
                "test-{}-{}",
                std::process::id(),
                Local::now().timestamp_millis()
            ));
        let root = base.join("大论文");
        // Synthetic fixtures only. No user workspace is scanned by tests.
        for relative in [
            "01 汇总论文/example.docx",
            "02 论文章节/第三章/第三章.docx",
            "03 论文插图/图1.1.png",
            "03 论文插图/图1.1.svg",
            "03 论文插图/图1.1_Visio.vsdx",
        ] {
            let file = root.join(relative);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, b"synthetic file for version tracking tests")?;
        }
        let mut s = Store::open(base.clone())?;
        let fig = s
            .lib
            .versions
            .iter()
            .find(|v| v.name == "图1.1")
            .unwrap()
            .clone();
        let doc = s
            .lib
            .versions
            .iter()
            .find(|v| v.name == "第三章")
            .unwrap()
            .clone();
        let run = |s: &mut Store, a: Value| s.run(&a, vec![]);
        let fid = run(&mut s, json!({"op":"new","id":fig.id}))?
            .as_u64()
            .unwrap();
        assert_eq!(s.lib.versions[s.lib.idx(fid)?].files.len(), 3);
        assert!(run(&mut s, json!({"op":"archive","ids":[fig.id,fid]})).is_err());
        assert!(fig.files.iter().all(|a| root.join(&a.path).is_file()));
        run(&mut s, json!({"op":"archive","ids":[fig.id]}))?;
        run(&mut s, json!({"op":"unarchive","ids":[fig.id]}))?;
        let path = root.join(&doc.files[0].path);
        let dest = path.with_file_name("第三章-重命名.docx");
        fs::rename(&path, &dest)?;
        run(&mut s, json!({"op":"scan"}))?;
        assert!(s.lib.versions[s.lib.idx(doc.id)?].files[0]
            .path
            .contains("重命名"));
        let copy = dest.with_file_name("第三章-副本.docx");
        copy_new(&dest, &copy)?;
        run(&mut s, json!({"op":"scan"}))?;
        let pending = s
            .lib
            .versions
            .iter()
            .find(|v| v.status == "pending")
            .unwrap()
            .id;
        run(
            &mut s,
            json!({"op":"confirm","id":pending,"kind":"doc","name":"第三章","use":false}),
        )?;
        assert!(s.lib.versions[s.lib.idx(doc.id)?].current);
        run(&mut s, json!({"op":"note","id":doc.id,"note":"保留"}))?;
        let mark = base.join("附件.md");
        fs::write(&mark, "试验")?;
        let new_id = s
            .run(
                &json!({"op":"import","name":"附件","kind":"doc"}),
                vec![mark.clone()],
            )?
            .as_u64()
            .unwrap();
        let note = root.join(&s.lib.versions[s.lib.idx(new_id)?].files[0].path);
        fs::rename(&note, base.join("临时移出.md"))?;
        run(&mut s, json!({"op":"scan"}))?;
        assert!(s.lib.versions[s.lib.idx(new_id)?].files[0].missing);
        let collision = dest.with_file_name("第三章_V3.docx");
        copy_new(&dest, &collision)?;
        assert!(run(&mut s, json!({"op":"new","id":doc.id})).is_err());
        assert!(check(&root, "../fail").is_err());
        let backup = s.backup(None)?;
        let restored = s.backup(Some(filename(&backup)))?;
        let other = Store::open(PathBuf::from(restored))?;
        assert!(other.lib.versions.iter().any(|v| v.note == "保留"));
        drop(s);
        let s = Store::open(base)?;
        assert_eq!(s.lib.versions[s.lib.idx(doc.id)?].note, "保留");
        Ok(())
    }
}
