# Use a project-local copy of a working rustup proxy if rustup.exe itself crashes.
# Never replaces executables in the user's .cargo or .rustup directories.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$installed = Get-Command rustup -ErrorAction SilentlyContinue
if ($installed) {
    $version = @(& $installed.Source --version 2>&1)
    if ($LASTEXITCODE -eq 0 -and ($version -join "`n") -match '(?m)^rustup ') {
        return $installed.Source
    }
    Write-Host "Installed rustup failed (exit $LASTEXITCODE); checking existing Cargo/Rust proxies."
}

if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) { throw 'A working rustup executable is required.' }
$cargoProxy = Get-Command cargo -CommandType Application -ErrorAction Stop
$rustcProxy = Get-Command rustc -CommandType Application -ErrorAction Stop
$cargoHash = (Get-FileHash -LiteralPath $cargoProxy.Source -Algorithm SHA256).Hash
$rustcHash = (Get-FileHash -LiteralPath $rustcProxy.Source -Algorithm SHA256).Hash
if ($cargoHash -ne $rustcHash) {
    throw 'Cargo/Rust executables are not identical rustup proxies; refusing to use them as rustup.'
}

$destination = Join-Path (Split-Path -Parent $PSScriptRoot) 'output\toolchain\rustup.exe'
New-Item -ItemType Directory -Path (Split-Path -Parent $destination) -Force | Out-Null
if (-not (Test-Path -LiteralPath $destination) -or
    (Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash -ne $cargoHash) {
    Copy-Item -LiteralPath $cargoProxy.Source -Destination $destination
}
$version = @(& $destination --version 2>&1)
if ($LASTEXITCODE -ne 0 -or ($version -join "`n") -notmatch '(?m)^rustup ') {
    throw "Project-local rustup failed. Output: $($version -join ' ')"
}
Write-Host "Using project-local $($version[0])."
return $destination
