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
    & rustc --edition 2021 -C opt-level=z -C panic=abort -C target-feature=+crt-static -C strip=symbols '-C' 'link-arg=/MANIFEST:EMBED' '-C' "link-arg=/MANIFESTINPUT:$manifest" src/main.rs -o $Out
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
