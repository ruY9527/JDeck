param([switch]$ContinueOnFailure, [switch]$Online, [string]$Proxy = '')
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
[Console]::OutputEncoding = [Text.UTF8Encoding]::new()
$OutputEncoding = [Text.UTF8Encoding]::new()
$projectRoot = Split-Path -Parent $PSScriptRoot
$runStamp = [DateTimeOffset]::UtcNow.ToString('yyyyMMdd-HHmmss-fff')
$logDirectory = Join-Path $projectRoot "output\verification\$runStamp"
New-Item -ItemType Directory -Path $logDirectory -Force | Out-Null
$script:results = @()
function Invoke-Check {
    param([string]$Name, [string]$Executable, [string[]]$Arguments)
    $log = Join-Path $logDirectory "$Name.log"
    Write-Host "Running $Executable $($Arguments -join ' ')"
    $previousErrorPreference = $ErrorActionPreference
    try {
        # Windows PowerShell 5 treats successful Cargo stderr as an error record.
        $ErrorActionPreference = 'Continue'
        & $Executable @Arguments 2>&1 | Tee-Object -FilePath $log | Out-Host
        $code = $LASTEXITCODE
    } finally { $ErrorActionPreference = $previousErrorPreference }
    $script:results += [pscustomobject]@{ name=$Name; command="$Executable $($Arguments -join ' ')"; exit_code=$code; log=$log }
    if ($code -ne 0 -and -not $ContinueOnFailure) { throw "Gate failed: $Name ($code)" }
}
Push-Location $projectRoot
$previousOffline = $env:CARGO_NET_OFFLINE
try {
    $env:CARGO_NET_OFFLINE = 'true'
    Invoke-Check 'prepare-shim' 'node' @('scripts/prepare-shim.mjs')
    Invoke-Check 'fmt' 'cargo' @('fmt','--all','--','--check')
    Invoke-Check 'check' 'cargo' @('check','--workspace','--all-targets','--offline','--locked')
    Invoke-Check 'clippy' 'cargo' @('clippy','--workspace','--all-targets','--offline','--locked','--','-D','warnings')
    Invoke-Check 'tests' 'cargo' @('test','--workspace','--offline','--locked','--no-fail-fast')
    Invoke-Check 'minimal-core' 'cargo' @('check','-p','jdeck-core','--no-default-features','--offline','--locked')
    Invoke-Check 'scan' 'cargo' @('run','--offline','--locked','-p','jdeck-core','--example','scan')
    Invoke-Check 'typecheck' 'npm' @('run','typecheck')
    Invoke-Check 'frontend-tests' 'npm' @('test')
    Invoke-Check 'frontend-build' 'npm' @('run','build')
    Invoke-Check 'desktop-build' 'cargo' @('build','--offline','--locked','-p','jdeck','--features','custom-protocol')
    if ([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT) {
        Invoke-Check 'packaged-shim' 'node' @('scripts/verify-bundle.mjs','--debug','--host','--staged-only')
    }
    Invoke-Check 'doctor' 'cargo' @('run','--offline','--locked','-p','jdeck-core','--example','validate_m4','--',(Join-Path $logDirectory 'doctor-profile'),'doctor')
    if ($Online) {
        $arguments = @('run','--offline','--locked','-p','jdeck-core','--example','validate_m4','--',(Join-Path $logDirectory 'download-profile'),'install')
        if ($Proxy) { $arguments += $Proxy }
        Invoke-Check 'online-install' 'cargo' $arguments
    }
} finally {
    $script:results | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $logDirectory 'results.json') -Encoding utf8
    if ($null -eq $previousOffline) { Remove-Item Env:CARGO_NET_OFFLINE -ErrorAction SilentlyContinue } else { $env:CARGO_NET_OFFLINE=$previousOffline }
    Pop-Location
}
if ($script:results | Where-Object { $_.exit_code -ne 0 }) { Write-Error "One or more gates failed; inspect $logDirectory"; exit 1 }
Write-Host "All requested gates passed. Logs: $logDirectory"
