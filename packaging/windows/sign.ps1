# Authenticode-sign files when a code-signing certificate is available; otherwise skip cleanly.
#
#   pwsh packaging/windows/sign.ps1 file1.exe file2.msi ...
#
# Environment (set from repository secrets):
#   WINDOWS_CERT_PFX_BASE64   base64 of the .pfx certificate (absent => skip, exit 0)
#   WINDOWS_CERT_PASSWORD     the .pfx password
#   WINDOWS_CERT_TIMESTAMP    optional timestamp server (default http://timestamp.digicert.com)
param([Parameter(ValueFromRemainingArguments = $true)][string[]]$Files)
$ErrorActionPreference = "Stop"
if (-not $env:WINDOWS_CERT_PFX_BASE64) {
    Write-Host "No signing certificate configured: leaving files unsigned."
    exit 0
}
$ts = if ($env:WINDOWS_CERT_TIMESTAMP) { $env:WINDOWS_CERT_TIMESTAMP } else { "http://timestamp.digicert.com" }
$pfx = Join-Path ([IO.Path]::GetTempPath()) "acd-sign.pfx"
[IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:WINDOWS_CERT_PFX_BASE64))
try {
    $signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" |
        Sort-Object FullName -Descending | Select-Object -First 1
    if (-not $signtool) { throw "signtool.exe not found" }
    foreach ($f in $Files) {
        & $signtool.FullName sign /fd SHA256 /tr $ts /td SHA256 /f $pfx /p $env:WINDOWS_CERT_PASSWORD $f
        if ($LASTEXITCODE -ne 0) { throw "signing failed for $f" }
        & $signtool.FullName verify /pa $f | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "signature check failed for $f" }
        Write-Host "Signed $f"
    }
} finally {
    Remove-Item $pfx -Force -ErrorAction SilentlyContinue
}
