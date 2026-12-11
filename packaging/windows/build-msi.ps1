# Build the Windows installer from a staged dist\acd folder.
#
#   pwsh packaging/windows/build-msi.ps1 -Source dist/acd -Version 0.1.0 -Out acd-0.1.0-windows-x64.msi
#
# Needs the WiX v5 dotnet tool: dotnet tool install --global wix --version 5.0.2
# then:  wix extension add -g WixToolset.UI.wixext/5.0.2
param(
    [Parameter(Mandatory = $true)][string]$Source,
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$Out
)
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$Source = (Resolve-Path $Source).Path

# MSI versions are numeric a.b.c (each part <= 65535). "v0.2.0-rc1" becomes 0.2.0.
$num = ($Version -replace '^v', '') -replace '[-+].*$', ''
if ($num -notmatch '^\d+\.\d+\.\d+$') { throw "Version '$Version' is not x.y.z" }

# The license dialog needs RTF; wrap the plain MIT text.
$lic = Get-Content (Join-Path $Source "LICENSE") -Raw
$esc = $lic -replace '\\', '\\\\' -replace '\{', '\{' -replace '\}', '\}' -replace "`r?`n", "\par`n"
$rtf = Join-Path $here "license.generated.rtf"
"{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\f0\fs20 $esc}" | Set-Content $rtf -Encoding ascii

$icon = Join-Path $here "acd.ico"
wix build (Join-Path $here "acd.wxs") `
    -arch x64 -ext WixToolset.UI.wixext `
    -d "Version=$num" -d "Source=$Source" -d "Icon=$icon" -d "LicenseRtf=$rtf" `
    -o $Out
if ($LASTEXITCODE -ne 0) { throw "wix build failed" }
Write-Host "Built $Out"
