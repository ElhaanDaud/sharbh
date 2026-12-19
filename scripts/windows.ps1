param(
  [ValidateSet("x64", "arm64", "all")]
  [string]$Arch = "all",
  [string]$OutDir = "",
  [switch]$DryRun
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent $ScriptDir
$Version = (Get-Content (Join-Path $RepoRoot "VERSION") -Raw).Trim()
if ([string]::IsNullOrWhiteSpace($OutDir)) {
  $OutDir = Join-Path $RepoRoot "dist\v$Version"
}

$Targets = if ($Arch -eq "all") {
  @("x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc")
} elseif ($Arch -eq "arm64") {
  @("aarch64-pc-windows-msvc")
} else {
  @("x86_64-pc-windows-msvc")
}

if ($DryRun) {
  Write-Host "[windows v$Version] Dry-run plan:"
  foreach ($t in $Targets) {
    Write-Host "  - cargo build --release --target $t -p ade-ui -p ade-daemon -p ade-pty-shim -p ade -p ade-tui"
    Write-Host "  - Package portable zip -> $OutDir\sharbh-v$Version-$t.zip"
    Write-Host "  - Package MSI (WiX v4) -> $OutDir\sharbh-v$Version-$t.msi"
    Write-Host "  - Package MSIX (makeappx) -> $OutDir\sharbh-v$Version-$t.msix"
    Write-Host "  - Optional Authenticode signing via signtool (SHARBH_PFX_PATH)"
  }
  Write-Host "  - Emit winget manifest template -> $OutDir\dev.sharbh.ade.yaml"
  exit 0
}

if (-not (Test-Path (Join-Path $RepoRoot "Cargo.toml"))) {
  throw "Workspace Cargo.toml not found yet (Full Vision Induction). Use -DryRun."
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

foreach ($t in $Targets) {
  cargo build --release --target $t -p ade-ui -p ade-daemon -p ade-pty-shim -p ade -p ade-tui
  $Stage = Join-Path $OutDir "stage-$t"
  if (Test-Path $Stage) { Remove-Item -Recurse -Force $Stage }
  New-Item -ItemType Directory -Force -Path $Stage | Out-Null

  foreach ($b in @("ade-ui.exe", "ade-daemon.exe", "ade-pty-shim.exe", "ade.exe", "ade-tui.exe")) {
    Copy-Item (Join-Path $RepoRoot "target\$t\release\$b") $Stage
  }
  Copy-Item (Join-Path $RepoRoot "LICENSE"), (Join-Path $RepoRoot "NOTICE"), (Join-Path $RepoRoot "README.md") $Stage

  if ($env:SHARBH_PFX_PATH -and (Get-Command signtool -ErrorAction SilentlyContinue)) {
    Get-ChildItem $Stage -Filter *.exe | ForEach-Object {
      signtool sign /fd SHA256 /f $env:SHARBH_PFX_PATH /p $env:SHARBH_PFX_PASS /tr http://timestamp.digicert.com /td SHA256 $_.FullName
    }
  }

  Compress-Archive -Path "$Stage\*" -DestinationPath (Join-Path $OutDir "sharbh-v$Version-$t.zip") -Force
  if (Get-Command wix -ErrorAction SilentlyContinue) {
    wix build -d Version="$Version" -d SourceDir="$Stage" -o (Join-Path $OutDir "sharbh-v$Version-$t.msi") (Join-Path $ScriptDir "sharbh.wxs")
  }
  if (Get-Command makeappx -ErrorAction SilentlyContinue) {
    makeappx pack /d $Stage /p (Join-Path $OutDir "sharbh-v$Version-$t.msix") /o
  }
  Remove-Item -Recurse -Force $Stage
}

@"
PackageIdentifier: dev.sharbh.ade
PackageVersion: $Version
PackageName: Sharbh
Publisher: Sarvex Jatasra
License: MIT
PackageUrl: https://github.com/sarvex/sharbh
"@ | Set-Content -Path (Join-Path $OutDir "dev.sharbh.ade.yaml") -Encoding UTF8
