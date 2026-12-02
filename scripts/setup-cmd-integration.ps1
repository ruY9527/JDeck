param([Parameter(Mandatory=$true)][string]$ProfileDirectory, [switch]$Install, [switch]$Remove)
$ErrorActionPreference = 'Stop'
if ($Install -and $Remove) { throw 'Choose either -Install or -Remove.' }
$profilePath = [IO.Path]::GetFullPath($ProfileDirectory)
$shims = Join-Path $profilePath 'shims'
$hook = Join-Path $profilePath 'jdeck-cmd-init.cmd'
$receiptPath = Join-Path $profilePath 'cmd-integration-receipt.json'
$registryPath = 'Software\Microsoft\Command Processor'
if ($profilePath.IndexOfAny([char[]]'"%!') -ge 0 -or $profilePath -match '[\r\n]') { throw 'This profile path cannot be safely represented in a CMD startup command.' }
if (-not (Test-Path -LiteralPath (Join-Path $shims 'java.exe') -PathType Leaf)) { throw 'Select a JDK in this profile first; its shims/java.exe is missing.' }
$entry = 'if exist "' + $hook + '" call "' + $hook + '"'

function Read-AutoRun {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($registryPath)
    try {
        if ($null -eq $key -or $key.GetValueNames() -notcontains 'AutoRun') { return @{ exists=$false; value=$null; kind=$null } }
        $kind = $key.GetValueKind('AutoRun').ToString()
        if ($kind -notin @('String','ExpandString')) { throw 'Existing CMD AutoRun is not a string. No changes made.' }
        return @{ exists=$true; value=$key.GetValue('AutoRun',$null,[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames); kind=$kind }
    } finally { if ($null -ne $key) { $key.Dispose() } }
}
function Matches($actual,$expected) {
    return $actual.exists -eq $expected.exists -and $actual.value -ceq $expected.value -and $actual.kind -eq $expected.kind
}
function Write-AutoRun($state) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($registryPath)
    try {
        if ($state.exists) { $key.SetValue('AutoRun',[string]$state.value,[Microsoft.Win32.RegistryValueKind]([Enum]::Parse([Microsoft.Win32.RegistryValueKind],$state.kind))) }
        else { $key.DeleteValue('AutoRun',$false) }
    } finally { $key.Dispose() }
}

if ($Remove) {
    $receipt = Get-Content -LiteralPath $receiptPath -Raw -Encoding utf8 | ConvertFrom-Json
    if ($receipt.schema_version -ne 1 -or $receipt.profile -cne $profilePath) { throw 'Unrecognized CMD integration receipt.' }
    $actual = Read-AutoRun
    if (-not (Matches $actual $receipt.after)) { throw 'CMD AutoRun changed after setup. Refusing to overwrite later edits.' }
    Write-AutoRun $receipt.before
    Write-Host 'Restored the exact previous user CMD AutoRun. Existing CMD windows are unchanged.'
    exit 0
}

$prefixLength = $shims.Length + 1
$contents = @('@rem Managed by JDeck - CMD PATH only','@if not exist "%~dp0shims\java.exe" exit /b 0',('@if /I "%PATH:~0,' + $prefixLength + '%"=="%~dp0shims;" exit /b 0'),'@set "PATH=%~dp0shims;%PATH%"') -join "`r`n"
$contents += "`r`n"
if (Test-Path -LiteralPath $hook) {
    if ([IO.File]::ReadAllText($hook) -cne $contents) { throw 'Existing CMD hook differs from the managed template. No changes made.' }
} else { [IO.File]::WriteAllText($hook,$contents,[Text.ASCIIEncoding]::new()) }
if (-not $Install) {
    Write-Host "Prepared CMD hook: $hook"
    Write-Host 'No registry changes made. To connect future ordinary CMD windows, run this script in a regular PowerShell with -Install.'
    Write-Output ('set "PATH=' + $shims + ';%PATH%"')
    exit 0
}

# This runs only when the user invokes -Install. It never requests elevation,
# edits HKLM, changes JAVA_HOME, or replaces another program's AutoRun content.
$before = Read-AutoRun
if (Test-Path -LiteralPath $receiptPath) {
    $receipt = Get-Content -LiteralPath $receiptPath -Raw -Encoding utf8 | ConvertFrom-Json
    if ($receipt.schema_version -ne 1 -or $receipt.profile -cne $profilePath) { throw 'Unrecognized CMD integration receipt.' }
    if (Matches $before $receipt.after) { Write-Host 'JDeck CMD integration is already installed.'; exit 0 }
    if (-not (Matches $before $receipt.before)) { throw 'CMD AutoRun changed after the previous setup. No changes made.' }
}
if ($before.value -like '*jdeck-cmd-init.cmd*') { throw 'Another JDeck CMD hook is present. Remove that integration before changing profiles.' }
$value = if ($before.exists -and -not [string]::IsNullOrWhiteSpace($before.value)) { $before.value + ' & ' + $entry } else { $entry }
$after = @{ exists=$true; value=$value; kind=$(if ($before.exists) { $before.kind } else { 'ExpandString' }) }
$receipt = @{ schema_version=1; profile=$profilePath; before=$before; after=$after }
$backupDirectory = Join-Path $profilePath 'backups'
New-Item -ItemType Directory -Path $backupDirectory -Force | Out-Null
$backupPath = Join-Path $backupDirectory ('cmd-autorun-' + [DateTimeOffset]::UtcNow.ToString('yyyyMMdd-HHmmss-fff') + '.json')
$json = $receipt | ConvertTo-Json -Depth 6
[IO.File]::WriteAllText($backupPath,$json,[Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText($receiptPath,$json,[Text.UTF8Encoding]::new($false))
if (-not (Matches (Read-AutoRun) $before)) { throw 'CMD AutoRun changed while preparing setup. No changes made.' }
Write-AutoRun $after
if (-not (Matches (Read-AutoRun) $after)) { throw 'CMD AutoRun verification failed. Inspect the saved backup before retrying.' }
Write-Host "Installed user CMD integration. Backup: $backupPath"
Write-Host 'Open one new ordinary CMD (without /D), run where java, then switch JDK in JDeck and run java -version again in that same window.'
