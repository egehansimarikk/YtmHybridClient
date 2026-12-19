param(
    [string]$Version = "0.4.4",
    [string]$Executable = "target/release/ytm-hybrid.exe",
    [string]$Output = "dist"
)

$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "../..")
$source = Resolve-Path (Join-Path $root $Executable)
$sourceDir = Split-Path -Parent $source.Path
$outputPath = Join-Path $root $Output
New-Item -ItemType Directory -Force $outputPath | Out-Null
$outputDir = (Resolve-Path $outputPath).Path

$iscc = @(
    (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6/ISCC.exe")
    (Join-Path $env:LOCALAPPDATA "Programs/Inno Setup 6/ISCC.exe")
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) {
    throw "Inno Setup 6 is not installed"
}

$cleanVersion = $Version.TrimStart("v")
& $iscc "/DSourcePath=$sourceDir" "/DAppVersion=$cleanVersion" "/DOutputDir=$outputDir" (Join-Path $PSScriptRoot "ytmhybrid.iss")
if ($LASTEXITCODE -ne 0) {
    throw "Inno Setup failed with exit code $LASTEXITCODE"
}
