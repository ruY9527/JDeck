param([Parameter(Mandatory=$true)][string]$ProfileDirectory, [switch]$Wait)
$ErrorActionPreference = 'Stop'
$profilePath = [IO.Path]::GetFullPath($ProfileDirectory)
$shims = Join-Path $profilePath 'shims'
if (-not (Test-Path -LiteralPath (Join-Path $shims 'java.exe') -PathType Leaf)) { throw 'JDeck shims/java.exe is missing.' }
$previousPath = $env:PATH
$previousSelection = $env:JDECK_JAVA_VERSION
try {
    $env:PATH = $shims + ';' + $env:PATH
    Remove-Item Env:JDECK_JAVA_VERSION -ErrorAction SilentlyContinue
    $cmd = Join-Path (Join-Path $env:SystemRoot 'System32') 'cmd.exe'
    $process = Start-Process -FilePath $cmd -ArgumentList '/D','/K','title JDeck Java CMD & where java & java -version' -WorkingDirectory $profilePath -WindowStyle Normal -Verb Open -PassThru
    Write-Host "Opened JDeck Java CMD, PID $($process.Id). Run where java and java -version."
    if ($Wait) { $process.WaitForExit(); Write-Host "CMD exited: $($process.ExitCode)" }
} finally {
    $env:PATH = $previousPath
    if ($null -eq $previousSelection) { Remove-Item Env:JDECK_JAVA_VERSION -ErrorAction SilentlyContinue } else { $env:JDECK_JAVA_VERSION = $previousSelection }
}
