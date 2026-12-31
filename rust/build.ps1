param(
    [string]$Out = "..\dist\InstantLabelPrinter.exe"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root
try {
    $dir = Split-Path -Parent $Out
    if ($dir) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
    $manifest = Join-Path $root "src\app.manifest"
    $iconRc = Join-Path $root "icon.rc"
    $iconRes = Join-Path $root "icon.res"
    $rcArgs = @()
    if (Test-Path $iconRc) {
        $rc = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin" -Recurse -Filter "rc.exe" -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match "\\x64\\" } |
            Sort-Object FullName -Descending |
            Select-Object -First 1
        if ($rc) {
            & $rc.FullName /nologo /fo $iconRes $iconRc
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            $rcArgs = @("-C", "link-arg=$iconRes")
        }
    }
    & rustc --edition 2021 -C opt-level=z -C panic=abort -C target-feature=+crt-static -C strip=symbols '-C' 'link-arg=/MANIFEST:EMBED' '-C' "link-arg=/MANIFESTINPUT:$manifest" @rcArgs src/main.rs -o $Out
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
