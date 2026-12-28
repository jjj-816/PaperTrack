<div align="center">
  <img src="src/logo.svg" width="80" alt="PaperTrack">
  <h1>PaperTrack</h1>
  <p><strong>Keep a version you can return to.</strong></p>
  <p>Windows x64 · Local files · No account · MIT</p>
  <p><a href="README.md">简体中文</a> · English · <a href="https://github.com/jjj-816/PaperTrack/releases">Downloads</a> · <a href="CHANGELOG.md">Changelog</a></p>
</div>

Your supervisor is reading V4 while you rewrite a section in V5. **New version** copies the current files, numbers the copy and makes it active. V4 stays on disk and can be selected again.

Use Word, Visio or File Explorer as usual. PaperTrack tracks chapters, manuscripts and figures locally. The desktop interface is currently in Simplified Chinese.

![Dashboard showing the fictional Moonbay project](docs/dashboard.png)

## Try the demo

1. Get the installer or extract the portable ZIP from [Releases](https://github.com/jjj-816/PaperTrack/releases). Run PaperTrack.exe from a writable directory. Requires Windows x64 and [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Preview binaries are unsigned.
2. Extract **Moonbay-Demo.zip** separately. Click 选择论文目录 on the dashboard and select the extracted Moonbay Demo folder. Switch folders later under 设置.
3. Open 汇总论文, create a version with 新建版本, add a note with 备注 and click the star. V4 stays in the history.
4. In 插图管理, open 图3.1 and choose 版本对比 to see the additional series in V2.

All islands, observations, manuscripts and plots in the demo are fictional. Generate the sample locally with `python demo/generate.py "Moonbay Demo"` using Python 3.10+ and a new output directory. No third-party Python packages are needed.

![Creating a manuscript version, adding a note and starring it](docs/versions.gif)

## Workflows

| Task | How it works |
| --- | --- |
| Draft chapters | Add and rename independent documents. Use custom chapter names, appendices or numbers beyond six. |
| Revise a full manuscript | Work directly on the combined file. A separate formatting copy never writes back to the manuscript. |
| Duplicate files in Explorer | Review detected files on the dashboard. New candidates for an existing document remain alternatives until you adopt them. |
| Edit figures | Group formats, append a preview, select an SVG or Visio file and compare two versions. Selecting a file does not edit embedded Word figures. |
| Retrieve older work | Press Ctrl+K to search names, versions and notes. Adopt a version or create a new copy from it. |
| Archive drafts | Move inactive files to the archive individually or in batches. Unarchive to return them to the workspace. |

![Figure gallery](docs/gallery.png)

<details>
<summary>Figure comparison and manuscript history</summary>

![Comparison of synthetic curves](docs/compare.png)
![Manuscript history](docs/history.png)
</details>

## Storage and recovery

On first launch the application creates an empty `PaperTrack Library` next to the executable. You can select a dedicated writable local folder instead. Each folder has an independent SQLite database. Review the first scan because grouping and adoption are inferred from names, locations and modification times.

```text
Library/
├── 01 汇总论文/       Full manuscripts
├── 02 论文章节/       Independent documents
├── 03 论文插图/       Figures
├── 90 归档文档/       Archived files
└── .papertrack/
    ├── papertrack.db
    └── backups/
```

- Supported formats include DOC, DOCX, PDF, Markdown, PNG, JPG, JPEG, SVG and VSDX. Use matching stems such as `fig7_1_v2.png` and `fig7_1_v2.svg`. Add a preview for Visio files.
- **Ctrl+S overwrites the working file.** Create a version before important changes. Monitoring does not preserve overwritten bytes. Cross-volume moves, file replacement and reused figure numbers can require review.
- Select a dedicated directory. Temporary files, dot directories and auxiliary categories such as 04, 05 and 99 are excluded from the version list. Reparse points may prevent a scan.
- Close documents before backing up. Backups include library files and the database, even materials excluded from version tracking, skipping .papertrack subtrees. Restore creates a separate sibling directory. Keep an additional backup on another drive.
- `PaperTrack.settings.db` next to the executable stores the selected path. To migrate, exit and move the entire library including .papertrack. Keep personal files and screenshots outside source control.

## Build and test

Install Git, PowerShell, Node.js 22.12+, Rust MSVC 1.87+, Visual Studio 2022 C++ Build Tools and the Windows SDK. Packaging also requires Python 3.10+.

```powershell
git clone https://github.com/jjj-816/PaperTrack.git
Set-Location PaperTrack
.\build.ps1
.\PaperTrack.exe
```

The Vue 3 and TypeScript interface lives in `src/`. The Tauri 2 desktop layer uses Rust, SQLite and notify in `src-tauri/`. No development server is needed to run the app.

```powershell
$env:CARGO_HOME = Join-Path $PWD '.build/cargo'
$env:CARGO_TARGET_DIR = Join-Path $PWD '.build/target'
cargo test --release --locked --manifest-path src-tauri/Cargo.toml
.\packaging\package.ps1
```

The regression tests generate isolated fixtures. CI builds, tests and packages Windows artifacts. A version tag creates a draft release for manual review.

## License

[MIT](LICENSE). Please use fictional reproductions when reporting issues and remove personal filenames, paths and screenshots.
