<#
.SYNOPSIS
  Builds Windows native installers (.msi and Burn .exe) from an already-validated portable ZIP.
.DESCRIPTION
  Reuses the validated wasma.exe binary without recompiling (AN-080 §3.5).
  Requires WiX Toolset v4 (`wix` CLI) with WixToolset.Bal.wixext.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$PortableZip,

    [Parameter(Mandatory = $true)]
    [string]$Version,

    [Parameter(Mandatory = $true)]
    [string]$OutputDir
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# Normalize semantic version for MSI (strip leading 'v' and any prerelease suffix for MSI Version field)
$CleanVersion = $Version.TrimStart('v')
if ($CleanVersion -match '^(\d+\.\d+\.\d+)') {
    $MsiVersion = $Matches[1]
} else {
    throw "Unsupported version format for Windows MSI: '$Version'"
}

if (-not (Test-Path $PortableZip)) {
    throw "Validated portable ZIP not found: $PortableZip"
}

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$WorkDir = Join-Path ([System.IO.Path]::GetTempPath()) ("wasma-win-pkg-" + [System.Guid]::NewGuid().ToString('N'))
$StagingDir = Join-Path $WorkDir 'staging'
New-Item -ItemType Directory -Path $StagingDir -Force | Out-Null
New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null

try {
    Expand-Archive -Path $PortableZip -DestinationPath $StagingDir -Force

    foreach ($required in @('wasma.exe', 'LICENSE', 'README.md')) {
        $p = Join-Path $StagingDir $required
        if (-not (Test-Path $p)) {
            throw "Required validated file missing from portable ZIP: $required"
        }
    }

    $MsiOut = Join-Path $OutputDir "Wasma-v$MsiVersion-x64.msi"
    $ExeOut = Join-Path $OutputDir "WasmaSetup-v$MsiVersion-x64.exe"

    Write-Host "Building MSI: $MsiOut (ProductVersion=$MsiVersion)"
    & wix build `
        -arch x64 `
        -pdbtype none `
        -d "ProductVersion=$MsiVersion" `
        -d "StagingDir=$StagingDir" `
        -o $MsiOut `
        (Join-Path $ScriptDir 'Package.wxs')
    if ($LASTEXITCODE -ne 0) {
        throw "wix build (MSI) failed with exit code $LASTEXITCODE"
    }

    Write-Host "Building Burn EXE bundle: $ExeOut"
    & wix build `
        -arch x64 `
        -pdbtype none `
        -ext WixToolset.Bal.wixext `
        -d "ProductVersion=$MsiVersion" `
        -d "MsiPath=$MsiOut" `
        -o $ExeOut `
        (Join-Path $ScriptDir 'Bundle.wxs')
    if ($LASTEXITCODE -ne 0) {
        throw "wix build (Bundle EXE) failed with exit code $LASTEXITCODE"
    }

    Write-Host "Windows installers built successfully:"
    Get-Item $MsiOut, $ExeOut | Select-Object Name, Length
}
finally {
    if (Test-Path $WorkDir) {
        Remove-Item -Recurse -Force $WorkDir
    }
}
