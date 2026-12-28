$ErrorActionPreference="Stop"
Set-Location $PSScriptRoot
$env:CARGO_HOME=Join-Path $PSScriptRoot '.build/cargo'
$env:CARGO_TARGET_DIR=Join-Path $PSScriptRoot '.build/target'
$env:CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS='fallback'
if (!(Test-Path node_modules)) { npm ci --cache=.build/npm; if ($LASTEXITCODE) {throw "npm ci failed"} }
npm run build
if ($LASTEXITCODE) {throw "Frontend build failed"}
cargo build --locked --release --manifest-path src-tauri/Cargo.toml
if ($LASTEXITCODE) {throw "Native build failed"}
Copy-Item -LiteralPath .build/target/release/papertrack.exe -Destination PaperTrack.exe

if (!(Test-Path -LiteralPath "大论文")) { New-Item -ItemType Directory -Path "大论文" | Out-Null }
