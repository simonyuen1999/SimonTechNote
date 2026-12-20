# Build a release executable and package it in a local Windows folder.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

if ($env:OS -ne 'Windows_NT') {
    throw 'scripts/build-windows.ps1 must be run on Windows.'
}

function Set-NormalIntegrityIfNeeded {
    param([Parameter(Mandatory = $true)][string]$Path)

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
        & icacls.exe $Path /setintegritylevel Medium | Out-Null
        if ($LASTEXITCODE -ne 0) {
            throw "Could not give the executable a normal Windows integrity level: $Path"
        }
        $acl = (& icacls.exe $Path 2>&1 | Out-String)
        if ($acl -match 'Low Mandatory Level') {
            throw "The executable is still marked Low integrity: $Path"
        }
    }
}

$repoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
Push-Location -LiteralPath $repoRoot
try {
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
    if (Test-Path -LiteralPath $package) {
        Remove-Item -LiteralPath $package -Recurse -Force
    }
    New-Item -ItemType Directory -Path $package -Force | Out-Null
    $packagedBinary = Join-Path $package 'LearningMandarin.exe'
    Copy-Item -LiteralPath $binary -Destination $packagedBinary
    Set-NormalIntegrityIfNeeded -Path $packagedBinary

    Write-Host "Built: $packagedBinary"
} finally {
    Pop-Location
}
