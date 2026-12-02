param([switch]$Build, [switch]$PrepareOnly, [string]$ProfileDirectory = '')
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location $projectRoot
try {
    if ($Build) {
        & node scripts/prepare-shim.mjs
        if ($LASTEXITCODE -ne 0) { throw 'Could not prepare the native launcher.' }
        & npm run build
        if ($LASTEXITCODE -ne 0) { throw 'Frontend build failed.' }
        & cargo build --offline --locked -p jdeck --features custom-protocol
        if ($LASTEXITCODE -ne 0) { throw 'Desktop build failed.' }
    }
    $metadata = & cargo metadata --offline --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw 'Could not resolve the build directory.' }
    $targetDirectory = ($metadata | ConvertFrom-Json).target_directory
    $source = Join-Path $targetDirectory 'debug/jdeck.exe'
    $shimSource = Join-Path $projectRoot 'src-tauri/binaries/jdeck-shim'
    if (-not (Test-Path -LiteralPath $source -PathType Leaf) -or -not (Test-Path -LiteralPath $shimSource -PathType Leaf)) {
        throw 'Build JDeck first: .\scripts\start-jdeck.ps1 -Build'
    }
    # Each build gets a separate launch directory; a running older build stays intact.
    $appHash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.Substring(0, 12).ToLowerInvariant()
    $shimHash = (Get-FileHash -LiteralPath $shimSource -Algorithm SHA256).Hash.Substring(0, 8).ToLowerInvariant()
    $version = "$appHash-$shimHash"
    $directory = Join-Path $projectRoot "output/app/$version"
    New-Item -ItemType Directory -Path $directory -Force | Out-Null
    $executable = Join-Path $directory 'JDeck.exe'
    if (-not (Test-Path -LiteralPath $executable)) {
        Copy-Item -LiteralPath $shimSource -Destination (Join-Path $directory 'jdeck-shim')
        Copy-Item -LiteralPath $source -Destination $executable
    }
    if ((Get-FileHash -LiteralPath (Join-Path $directory 'jdeck-shim') -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath $shimSource -Algorithm SHA256).Hash) {
        throw 'The staged native launcher differs from the current build.'
    }
    if ($PrepareOnly) { Write-Output $executable; return }
    $previousHome = $env:JDECK_HOME
    $previousWebview = $env:WEBVIEW2_USER_DATA_FOLDER
    try {
        if ($ProfileDirectory) {
            $env:JDECK_HOME = [IO.Path]::GetFullPath($ProfileDirectory)
        } else {
            Remove-Item Env:JDECK_HOME -ErrorAction SilentlyContinue
        }
        Remove-Item Env:WEBVIEW2_USER_DATA_FOLDER -ErrorAction SilentlyContinue
        Start-Process -FilePath $executable -WorkingDirectory $projectRoot -WindowStyle Normal | Out-Null
        Write-Host "Started $executable"
    } finally {
        if ($null -eq $previousHome) { Remove-Item Env:JDECK_HOME -ErrorAction SilentlyContinue } else { $env:JDECK_HOME = $previousHome }
        if ($null -eq $previousWebview) { Remove-Item Env:WEBVIEW2_USER_DATA_FOLDER -ErrorAction SilentlyContinue } else { $env:WEBVIEW2_USER_DATA_FOLDER = $previousWebview }
    }
} finally { Pop-Location }
