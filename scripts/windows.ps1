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

# 14 v0.1.0 desktop runtime binaries (excludes dev/CI srx-drive; v0.2.0 expands to 16).
$DesktopBins = @(
  "srxd.exe", "srx-proxy.exe", "srx-jail.exe",
  "srx-ui.exe", "srx-pty.exe", "srx.exe", "srx-tui.exe",
  "srx-agent.exe", "srx-llm.exe", "srx-index.exe",
  "srx-verify.exe", "srx-oracle.exe", "srx-lint.exe", "srx-relay.exe"
)

if ($DryRun) {
  Write-Host "[windows v$Version] Dry-run plan (3 isolated builds, 14 v0.1.0 binaries, excluding srx-drive; v0.2.0 expands to 16):"
  foreach ($t in $Targets) {
    Write-Host "  - Target ${t}:"
    Write-Host "      Pass 1: cargo build --release --target $t -p srxd --no-default-features"
    Write-Host "      Pass 2: cargo build --release --target $t -p srx-sandbox --bins --features proxy,jail"
    Write-Host "      Pass 3: cargo build --release --target $t -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay"
    Write-Host "      Package portable zip -> $OutDir\sharbh-v$Version-$t.zip"
    Write-Host "      Package MSI (WiX v4 per-user, scripts/sharbh.wxs) -> $OutDir\sharbh-v$Version-$t.msi"
    Write-Host "      Package MSIX (makeappx) -> $OutDir\sharbh-v$Version-$t.msix"
    Write-Host "      Optional Authenticode signing via signtool (SHARBH_PFX_PATH)"
  }
  Write-Host "  - Emit winget v1.6.0 singleton manifest -> $OutDir\dev.sharbh.srx.yaml"
  exit 0
}

if (-not (Test-Path (Join-Path $RepoRoot "crates\srxd"))) {
  throw "Runtime crate crates\srxd not found yet (v0.0.1 design hold). Use -DryRun."
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$ShaMap = @{}

foreach ($t in $Targets) {
  # Pass 1: immutable daemon without sandbox proxy/kdf feature unification.
  cargo build --release --target $t -p srxd --no-default-features
  # Pass 2: isolated proxy and single-threaded jail trampoline binaries.
  cargo build --release --target $t -p srx-sandbox --bins --features proxy,jail
  # Pass 3: GUI desktop, relay, verify, index, oracle, and v0.1.0 runtime binaries (excludes dev/CI srx-drive; v0.2.0 expands to 16).
  cargo build --release --target $t -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay

  $Stage = Join-Path $OutDir "stage-$t"
  if (Test-Path $Stage) { Remove-Item -Recurse -Force $Stage }
  New-Item -ItemType Directory -Force -Path $Stage | Out-Null

  foreach ($b in $DesktopBins) {
    Copy-Item (Join-Path $RepoRoot "target\$t\release\$b") $Stage
  }
  Copy-Item (Join-Path $RepoRoot "LICENSE"), (Join-Path $RepoRoot "NOTICE"), (Join-Path $RepoRoot "README.md") $Stage

  if ($env:SHARBH_PFX_PATH -and (Get-Command signtool -ErrorAction SilentlyContinue)) {
    Get-ChildItem $Stage -Filter *.exe | ForEach-Object {
      signtool sign /fd SHA256 /f $env:SHARBH_PFX_PATH /p $env:SHARBH_PFX_PASS /tr http://timestamp.digicert.com /td SHA256 $_.FullName
    }
  }

  Compress-Archive -Path "$Stage\*" -DestinationPath (Join-Path $OutDir "sharbh-v$Version-$t.zip") -Force
  $MsiPath = Join-Path $OutDir "sharbh-v$Version-$t.msi"
  if (Get-Command wix -ErrorAction SilentlyContinue) {
    wix build -d Version="$Version" -d SourceDir="$Stage" -o $MsiPath (Join-Path $ScriptDir "sharbh.wxs")
    $ShaMap[$t] = (Get-FileHash -Algorithm SHA256 -Path $MsiPath).Hash
  } else {
    $ShaMap[$t] = "<SHA256_PENDING>"
  }
  if (Get-Command makeappx -ErrorAction SilentlyContinue) {
    makeappx pack /d $Stage /p (Join-Path $OutDir "sharbh-v$Version-$t.msix") /o
  }
  Remove-Item -Recurse -Force $Stage
}

$X64Sha = if ($ShaMap.ContainsKey("x86_64-pc-windows-msvc")) { $ShaMap["x86_64-pc-windows-msvc"] } else { "<SHA256_PENDING>" }
$Arm64Sha = if ($ShaMap.ContainsKey("aarch64-pc-windows-msvc")) { $ShaMap["aarch64-pc-windows-msvc"] } else { "<SHA256_PENDING>" }

@"
PackageIdentifier: dev.sharbh.srx
PackageVersion: $Version
PackageLocale: en-US
Publisher: Sarvex Jatasra
PackageName: Sharbh
PackageUrl: https://github.com/sarvex/sharbh
License: MIT
ShortDescription: Modular pure-Rust Agentic Development Environment
Installers:
  - Architecture: x64
    InstallerType: wix
    Scope: user
    InstallerUrl: https://github.com/sarvex/sharbh/releases/download/v$Version/sharbh-v$Version-x86_64-pc-windows-msvc.msi
    InstallerSha256: $X64Sha
  - Architecture: arm64
    InstallerType: wix
    Scope: user
    InstallerUrl: https://github.com/sarvex/sharbh/releases/download/v$Version/sharbh-v$Version-aarch64-pc-windows-msvc.msi
    InstallerSha256: $Arm64Sha
ManifestType: singleton
ManifestVersion: 1.6.0
"@ | Set-Content -Path (Join-Path $OutDir "dev.sharbh.srx.yaml") -Encoding UTF8
