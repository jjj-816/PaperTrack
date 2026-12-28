$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
New-Item -Path release -ItemType Directory -Force | Out-Null
$nsis = '.build/nsis/nsis-3.11/makensis.exe'
if (!(Test-Path $nsis)) {
    New-Item -ItemType Directory -Force .build | Out-Null
    Invoke-WebRequest -Uri 'https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.11/nsis-3.11.zip' -OutFile '.build/nsis.zip'
    if ((Get-FileHash '.build/nsis.zip').Hash -ne 'C7D27F780DDB6CFFB4730138CD1591E841F4B7EDB155856901CDF5F214394FA1') {throw 'NSIS digest mismatch'}
    Expand-Archive .build/nsis.zip -DestinationPath .build/nsis -Force
}
& $nsis /V2 packaging/installer.nsi
if ($LASTEXITCODE) {throw 'Installer build failed'}
Compress-Archive -LiteralPath PaperTrack.exe,LICENSE -DestinationPath release/PaperTrack-1.1.0-x64-Portable.zip -Force
$sample=Join-Path .build ([guid]::NewGuid().ToString()+'/Moonbay Demo')
python -X utf8 demo/generate.py $sample
if ($LASTEXITCODE) {throw 'Demo generation failed'}
Compress-Archive -LiteralPath $sample -DestinationPath release/Moonbay-Demo.zip -Force
$files='PaperTrack-1.1.0-x64-Setup.exe','PaperTrack-1.1.0-x64-Portable.zip','Moonbay-Demo.zip'
$files | ForEach-Object { (Get-FileHash "release/$_").Hash.ToLower()+'  '+$_ } | Set-Content release/SHA256SUMS.txt -Encoding ascii
