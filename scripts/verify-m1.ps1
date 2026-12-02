param([switch]$InstallDependencies, [switch]$Offline, [string]$Proxy = '')

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
[Console]::OutputEncoding = [Text.UTF8Encoding]::new()
$OutputEncoding = [Text.UTF8Encoding]::new()
$projectRoot = Split-Path -Parent $PSScriptRoot
$logDirectory = Join-Path $projectRoot 'output\verification'
$progressPath = Join-Path $projectRoot 'plan\PROGRESS.md'
$runStamp = [DateTimeOffset]::UtcNow.ToString('yyyyMMdd-HHmmss')
New-Item -ItemType Directory -Path $logDirectory -Force | Out-Null

function Invoke-Check {
    param([string]$Name, [string]$Executable, [string[]]$Arguments)
    $logPath = Join-Path $logDirectory "$runStamp-$Name.log"
    # Tee-Object does not create a file when a successful command is silent.
    New-Item -ItemType File -Path $logPath -Force | Out-Null
    Write-Host "Running: $Executable $($Arguments -join ' ')"
    & $Executable @Arguments 2>&1 | Tee-Object -FilePath $logPath | Out-Host
    $code = $LASTEXITCODE
    $lines = @(Get-Content -LiteralPath $logPath -Encoding utf8)
    $excerpt = ($lines | Select-Object -Last 12) -join "`n"
    $entry = @"

### 验证执行：$Name ($runStamp UTC)

命令：``$Executable $($Arguments -join ' ')``；退出码：``$code``。

输出末尾（完整输出：``output/verification/$runStamp-$Name.log``）：

``````text
$excerpt
``````
"@
    Add-Content -LiteralPath $progressPath -Value $entry -Encoding utf8
    if ($code -ne 0) { throw "M1 gate blocked: $Name failed (exit $code). See $logPath" }
}

$previousOffline = $env:CARGO_NET_OFFLINE
$savedProxyEnvironment = @{}
Push-Location $projectRoot
try {
    if ($Proxy) {
        if ($Offline) { throw '-Proxy and -Offline cannot be used together.' }
        [Uri]$proxyUri = $Proxy
        if (-not $proxyUri.IsAbsoluteUri -or $proxyUri.Scheme -notin @('http','https') -or -not $proxyUri.Host) {
            throw '-Proxy must be an absolute HTTP/HTTPS proxy URL.'
        }
        foreach ($key in @('HTTP_PROXY','HTTPS_PROXY','ALL_PROXY','npm_config_proxy','npm_config_https_proxy','CARGO_HTTP_PROXY','NO_PROXY')) {
            $savedProxyEnvironment[$key] = [Environment]::GetEnvironmentVariable($key, 'Process')
            $value = if ($key -eq 'NO_PROXY') { 'localhost,127.0.0.1,::1' } else { $Proxy }
            [Environment]::SetEnvironmentVariable($key, $value, 'Process')
        }
        Write-Host "Using proxy $($proxyUri.Scheme)://$($proxyUri.Host):$($proxyUri.Port)."
    }
    if ($Offline) { $env:CARGO_NET_OFFLINE = 'true' }
    Invoke-Check 'rustc-version' 'rustc' @('--version')
    Invoke-Check 'cargo-version' 'cargo' @('--version')
    Invoke-Check 'node-version' 'node' @('--version')
    $rustupExecutable = & (Join-Path $PSScriptRoot 'resolve-rustup.ps1')
    Invoke-Check 'rustup-show' $rustupExecutable @('show')
    Invoke-Check 'rust-format' 'cargo' @('fmt', '--all', '--', '--check')
    if ($InstallDependencies) {
        [string[]]$installArgs = if (Test-Path -LiteralPath 'package-lock.json') { @('ci') } else { @('install') }
        if ($Offline) { $installArgs += '--offline' }
        Invoke-Check 'dependencies' 'npm' $installArgs
    }
    Invoke-Check 'icons' 'node' @('scripts/generate-icons.mjs')
    # Connectivity diagnostics are optional. Only actual build/test results gate M1.
    [string[]]$offlineArgs = @()
    if ($Offline) { $offlineArgs = @('--offline') }
    Invoke-Check 'workspace-check' 'cargo' (@('check', '--workspace', '--all-targets') + $offlineArgs)
    Invoke-Check 'workspace-test' 'cargo' (@('test', '--workspace') + $offlineArgs)
    Invoke-Check 'real-jdk-scan' 'cargo' (@('run') + $offlineArgs + @('-p', 'jdeck-core', '--example', 'scan'))
    Invoke-Check 'typecheck' 'npm' @('run', 'typecheck')
    Invoke-Check 'frontend-build' 'npm' @('run', 'build')
    Invoke-Check 'tauri-version' 'npm' @('run', 'tauri', '--', '--version')
    Write-Host 'All commands passed. Compare real-jdk-scan output with installed JDK release files before accepting M1.'
} finally {
    foreach ($key in $savedProxyEnvironment.Keys) {
        [Environment]::SetEnvironmentVariable($key, $savedProxyEnvironment[$key], 'Process')
    }
    if ($null -eq $previousOffline) { Remove-Item Env:CARGO_NET_OFFLINE -ErrorAction SilentlyContinue }
    else { $env:CARGO_NET_OFFLINE = $previousOffline }
    Pop-Location
}
