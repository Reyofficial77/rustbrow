# Build RustBrow tanpa Visual Studio, lalu buat paket web\RustBrow.zip
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$env:PATH = "C:\msys64\mingw64\bin;$env:PATH"
$target = "x86_64-pc-windows-gnu"

function Step($name, [scriptblock]$cmd) {
    Write-Host "`n== $name ==" -ForegroundColor Cyan
    & $cmd
    if ($LASTEXITCODE -ne 0) { throw "$name gagal (exit $LASTEXITCODE)" }
}

Step "Cek kode" { cargo check --target $target }
Step "Unit test" { cargo test --target $target }
Step "Build release" { cargo build --release --target $target }

$rel = "target\$target\release"
# Target GNU butuh WebView2Loader.dll di samping exe
$loader = Get-ChildItem $rel -Recurse -Filter WebView2Loader.dll |
    Where-Object { $_.DirectoryName -eq (Resolve-Path $rel).Path -or $_.Directory.Name -eq "x64" } |
    Select-Object -First 1
if (-not $loader) { throw "WebView2Loader.dll tidak ditemukan" }

New-Item -ItemType Directory -Force "dist\RustBrow" | Out-Null
Copy-Item "$rel\rustbrow.exe", $loader.FullName "dist\RustBrow" -Force
Compress-Archive -Path "dist\RustBrow\*" -DestinationPath "web\RustBrow.zip" -Force

$exe = (Get-Item "$rel\rustbrow.exe").Length / 1MB
Write-Host ("`nSELESAI. Ukuran exe: {0:N2} MB. Paket: web\RustBrow.zip" -f $exe) -ForegroundColor Green
