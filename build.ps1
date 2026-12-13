param(
    [ValidateSet("x64", "x86")]
    [string]$Architecture = "x64"
)

$ErrorActionPreference = "Stop"

$Target = if ($Architecture -eq "x64") { "x86_64-pc-windows-msvc" } else { "i686-pc-windows-msvc" }
$Artifact = Join-Path $PSScriptRoot "target\$Target\release\TICore_DLL.dll"
$Dist = Join-Path $PSScriptRoot "dist"
$Output = Join-Path $Dist "TICore-DLL.dll"

rustup target add $Target
if ($LASTEXITCODE -ne 0) { throw "Could not install Rust target $Target" }

Push-Location $PSScriptRoot
try {
    cargo build --release --target $Target
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed" }
} finally {
    Pop-Location
}

if (-not (Test-Path $Artifact)) {
    throw "Expected DLL was not produced: $Artifact"
}

New-Item -ItemType Directory -Force -Path $Dist | Out-Null
Copy-Item $Artifact $Output -Force
Write-Host "Built: $Output"
