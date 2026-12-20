# Build a release executable and package it in a local Windows folder.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

if ($env:OS -ne 'Windows_NT') {
    throw 'scripts/build-windows.ps1 must be run on Windows.'
}

function Set-NormalIntegrityIfNeeded {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [switch]$Directory
    )

    # Files built inside a Low-integrity sandbox/workspace inherit that label.
    # Windows would then launch the app at Low integrity too, hiding SAPI's
    # audio outputs from ISpVoice::Speak. A normal desktop build already has a
    # normal label; repair only when the artifact is explicitly marked Low.
    $acl = (& icacls.exe $Path 2>&1 | Out-String)
    if ($acl -match 'Low Mandatory Level') {
        # The user owns build outputs but a normal build folder does not grant
        # WRITE_OWNER, which Windows requires to change the mandatory label.
        $sid = [System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value
        & icacls.exe $Path /grant "*${sid}:(F)" | Out-Null
        if ($LASTEXITCODE -ne 0) {
            throw "Could not grant the current user control of the build output: $Path"
        }
        $level = if ($Directory) { '(OI)(CI)Medium' } else { 'Medium' }
        & icacls.exe $Path /setintegritylevel $level | Out-Null
        if ($LASTEXITCODE -ne 0) {
            throw "Could not give the build output a normal Windows integrity level: $Path"
        }
        $acl = (& icacls.exe $Path 2>&1 | Out-String)
        if ($acl -match 'Low Mandatory Level') {
            throw "The build output is still marked Low integrity: $Path"
        }
    }
}

$repoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
Push-Location -LiteralPath $repoRoot
try {
    # Repair the directories before Cargo links again. Otherwise a newly linked
    # target\release\LearningMandarin.exe inherits Low integrity again and
    # `cargo run --release` fails even though the packaged copy works.
    $targetDir = Join-Path $repoRoot 'target'
    $releaseDir = Join-Path $targetDir 'release'
    New-Item -ItemType Directory -Path $releaseDir -Force | Out-Null
    Set-NormalIntegrityIfNeeded -Path $targetDir -Directory
    Set-NormalIntegrityIfNeeded -Path $releaseDir -Directory

    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE"
    }

    $binary = Join-Path $repoRoot 'target\release\LearningMandarin.exe'
    if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) {
        throw "The release executable was not produced at $binary"
    }
    Set-NormalIntegrityIfNeeded -Path $binary

    # dist/ is generated output and is not tracked (see .gitignore).
    $package = Join-Path $repoRoot 'dist\LearningMandarin-windows'
    New-Item -ItemType Directory -Path $package -Force | Out-Null
    Set-NormalIntegrityIfNeeded -Path $package -Directory
    # Clear old package contents without deleting the folder itself: Explorer
    # or a terminal may legitimately have the folder open.
    Get-ChildItem -LiteralPath $package -Force | Remove-Item -Recurse -Force
    $packagedBinary = Join-Path $package 'LearningMandarin.exe'
    Copy-Item -LiteralPath $binary -Destination $packagedBinary
    Set-NormalIntegrityIfNeeded -Path $packagedBinary

    Write-Host "Built: $packagedBinary"
} finally {
    Pop-Location
}
