<div align="center">
  <img src="src/logo.svg" width="80" alt="PaperTrack">
  <h1>PaperTrack</h1>
  <p><strong>给论文留好每一个值得回去的版本。</strong></p>
  <p>Windows x64 · 本地优先 · 无需账号 · MIT</p>
  <p>简体中文 · <a href="README.en.md">English</a> · <a href="https://github.com/jjj-816/PaperTrack/releases">下载</a> · <a href="CHANGELOG.md">更新日志</a></p>
</div>

导师正在看 V4，你想在 V5 里重写一节。点一次 **新建版本**，PaperTrack 会复制当前文件、编号并切换到新版。旧稿留在原处，随时可以重新采用。

继续使用 Word、Visio 和文件资源管理器。PaperTrack 负责管理独立章节、完整稿和多格式插图，所有文件都在本地。

![虚构项目月湾群岛的工作台](docs/dashboard.png)

## 三分钟试用

1. 从 [Releases](https://github.com/jjj-816/PaperTrack/releases) 选择 Windows 安装包，或者将便携包解压到可写目录，运行 **PaperTrack.exe**。需要 Windows x64 和 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。预览版未进行代码签名。
2. 单独下载并解压 **Moonbay-Demo.zip**。在工作台点「选择论文目录」，选中解压后的 **Moonbay Demo** 文件夹。之后可在「设置」中切换目录。
3. 在「汇总论文」中从 V4 新建一版，写一条备注、点亮星标，再回到版本历史查看 V4。
4. 在「插图管理」打开图 3.1，点击「版本对比」，查看 V2 增加的第三条曲线。

演示中的岛屿、观测数据、文稿和图表全部虚构。没有示例包时也可以运行 `python demo/generate.py "Moonbay Demo"`，仅需 Python 3.10+ 标准库，输出目录必须尚不存在。

![从新建版本到添加备注和星标](docs/versions.gif)

## 日常使用

| 你想做什么 | 在哪里操作 |
| --- | --- |
| 分章写作 | 「论文章节」新增或重命名独立文档，章节数量不限。 |
| 直接修改整篇稿件 | 「汇总论文」管理整篇版本。单章排版副本独立保存，不回写正文。 |
| 继续用资源管理器复制文件 | 在工作台的待确认列表中指定归属。已有文档默认保留备选，不会抢占当前版。 |
| 管理一张图的多个格式 | 多选同版文件或追加格式。用 PNG 预览，指定 SVG 或 Visio 为论文用图。此标记不替换 Word 内嵌图。 |
| 找回旧稿 | Ctrl+K 搜索名称、版本或备注。可从历史版本新建，也可重新采用。 |
| 清理工作区 | 归档会移动实际文件，支持批量归档和取消归档。先切换采用版，再归档原版。 |

![月湾示例的插图画廊](docs/gallery.png)

<details>
<summary>查看插图对比和完整稿历史</summary>

![两版虚构观测曲线](docs/compare.png)
![完整稿历史](docs/history.png)
</details>

## 目录与数据安全

首次启动在程序旁创建空的 `PaperTrack Library`。也可选择其他独立、可写的本地文件夹。首次扫描按目录、文件名和修改时间推断分组与采用版，请核对结果。切换项目只切换索引，不搬迁原文件。

```text
项目目录/
├── 01 汇总论文/
├── 02 论文章节/
│   ├── 第七章/
│   └── 附录 A/
├── 03 论文插图/
│   └── 第七章/
├── 90 归档文档/
└── .papertrack/
    ├── papertrack.db
    └── backups/
```

- 支持 DOC、DOCX、PDF、Markdown、PNG、JPG、JPEG、SVG、VSDX。建议同版文件使用相同主名，例如 `图7.1_V2.png` 和 `图7.1_V2.svg`。仅有 Visio 文件时请追加预览图。
- **Ctrl+S 会覆盖正在编辑的文件。** 监听不会自动保留覆盖前的快照，重要改动请先新建版本。跨盘移动、替换原文件或重复图号可能需要重新确认。
- 不要选择整个磁盘或包含无关资料的上级目录。版本扫描跳过临时文件、点目录以及 04、05、99 开头的辅助分类等。目录链接和重解析点可能阻止扫描。
- 备份前请保存并关闭文档。完整备份包含所选目录的文件及数据库，包括不在版本列表中的材料，跳过 .papertrack 目录树。恢复会在项目旁创建新文件夹。建议把重要备份另存到其他磁盘。
- 软件在程序旁的 `PaperTrack.settings.db` 记录上次打开的位置。迁移时退出程序，保留整个项目及其 .papertrack 目录。不要将私人项目、数据库或截图提交到代码仓库。

## 从源码构建

需要 Git、PowerShell、Node.js 22.12+、Rust MSVC 1.87+、Visual Studio 2022 C++ 生成工具和 Windows SDK。打包演示数据还需要 Python 3.10+。

```powershell
git clone https://github.com/jjj-816/PaperTrack.git
Set-Location PaperTrack
.\build.ps1
.\PaperTrack.exe
```

`src/` 是 Vue 3 与 TypeScript 界面，`src-tauri/` 使用 Rust、Tauri 2、SQLite 和 notify。日常运行不需要 Node.js 或本地服务器。

```powershell
$env:CARGO_HOME = Join-Path $PWD '.build/cargo'
$env:CARGO_TARGET_DIR = Join-Path $PWD '.build/target'
cargo test --release --locked --manifest-path src-tauri/Cargo.toml
.\packaging\package.ps1
```

测试在隔离目录创建合成文件。Windows 工作流负责构建、回归测试和打包，推送版本标签时只创建待审核的 Release 草稿。

## 许可

[MIT License](LICENSE) · 欢迎提交问题。请用虚构数据复现，避免在截图、路径或附件中暴露真实材料。
