param(
    [Parameter(Mandatory = $true)][string]$JdkA,
    [Parameter(Mandatory = $true)][string]$JdkB
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
[Console]::OutputEncoding = [Text.UTF8Encoding]::new()
$OutputEncoding = [Text.UTF8Encoding]::new()
$projectRoot = Split-Path -Parent $PSScriptRoot
$logDirectory = Join-Path $projectRoot 'output\verification'
$progressPath = Join-Path $projectRoot 'plan\PROGRESS.md'
$runStamp = [DateTimeOffset]::UtcNow.ToString('yyyyMMdd-HHmmss-fff')
New-Item -ItemType Directory -Path $logDirectory -Force | Out-Null

function Invoke-M2Check {
    param([string]$Name, [string]$Executable, [string[]]$Arguments)
    $logPath = Join-Path $logDirectory "$runStamp-m2-$Name.log"
    New-Item -ItemType File -Path $logPath -Force | Out-Null
    Write-Host "Running: $Executable $($Arguments -join ' ')"
    & $Executable @Arguments 2>&1 | Tee-Object -FilePath $logPath | Out-Host
    $code = $LASTEXITCODE
    $excerpt = (Get-Content -LiteralPath $logPath -Encoding utf8 | Select-Object -Last 16) -join "`n"
    $entry = @"

### M2 验证：$Name ($runStamp UTC)

命令：``$Executable $($Arguments -join ' ')``；退出码：``$code``。

完整日志：``output/verification/$runStamp-m2-$Name.log``。

``````text
$excerpt
``````
"@
    Add-Content -LiteralPath $progressPath -Value $entry -Encoding utf8
    if ($code -ne 0) { throw "M2 gate blocked: $Name (exit $code). See $logPath" }
}

$previousOffline = $env:CARGO_NET_OFFLINE
Push-Location $projectRoot
try {
    $env:CARGO_NET_OFFLINE = 'true'
    Invoke-M2Check 'format' 'cargo' @('fmt','--all','--','--check')
    Invoke-M2Check 'check' 'cargo' @('check','--workspace','--all-targets','--offline')
    Invoke-M2Check 'clippy' 'cargo' @('clippy','--workspace','--all-targets','--offline','--','-D','warnings')
    Invoke-M2Check 'tests' 'cargo' @('test','--workspace','--offline','--no-fail-fast')
    Invoke-M2Check 'minimal-core' 'cargo' @('check','-p','jdeck-core','--no-default-features','--offline')
    Invoke-M2Check 'shim-release' 'cargo' @('build','--offline','-p','jdeck-shim','--release')
    Invoke-M2Check 'typecheck' 'npm' @('run','typecheck')
    Invoke-M2Check 'frontend-build' 'npm' @('run','build')
    $metadata = & cargo metadata --offline --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw 'Cannot resolve Cargo target directory.' }
    $targetDirectory = ($metadata | ConvertFrom-Json).target_directory
    $binaryName = if ([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT) { 'jdeck-shim.exe' } else { 'jdeck-shim' }
    $shimExecutable = Join-Path (Join-Path $targetDirectory 'release') $binaryName
    Invoke-M2Check 'real-hot-switch' 'cargo' @('run','--offline','-p','jdeck-core','--example','shim_hot_switch','--',$shimExecutable,$JdkA,$JdkB,'--with-current')
    Write-Host 'All M2 commands passed, including native current-link switching and real JVM selection.'
} finally {
    if ($null -eq $previousOffline) { Remove-Item Env:CARGO_NET_OFFLINE -ErrorAction SilentlyContinue }
    else { $env:CARGO_NET_OFFLINE = $previousOffline }
    Pop-Location
}
