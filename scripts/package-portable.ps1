param([switch]$Build, [switch]$IncludeSource)
# PowerShell 5.1 has no PSNativeCommandUseErrorActionPreference and, under 'Stop',
# treats ordinary native stderr (cargo/npm progress) as terminating errors. Every
# native call below checks $LASTEXITCODE explicitly, so 'Continue' keeps all
# failure detection while making the script work on both Windows PowerShell 5.1
# and PowerShell 7+.
if ($PSVersionTable.PSVersion.Major -lt 7) {
    $ErrorActionPreference = 'Continue'
} else {
    $ErrorActionPreference = 'Stop'
    $PSNativeCommandUseErrorActionPreference = $false
}
if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) { throw 'Portable packaging currently supports native Windows builds.' }
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location $projectRoot
try {
    if ($Build) {
        & node scripts/prepare-shim.mjs
        if ($LASTEXITCODE -ne 0) { throw 'Shim preparation failed.' }
        & npm run build
        if ($LASTEXITCODE -ne 0) { throw 'Frontend build failed.' }
        & cargo build --release --offline --locked -p jdeck --features custom-protocol
        if ($LASTEXITCODE -ne 0) { throw 'Release desktop build failed.' }
    }
    $metadata = & cargo metadata --offline --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw 'Cannot resolve the build directory.' }
    $targetDirectory = ($metadata | ConvertFrom-Json).target_directory
    $target = ((& rustc -vV) | Select-String '^host: (.+)$').Matches.Groups[1].Value
    if ($target -notin @('x86_64-pc-windows-msvc','aarch64-pc-windows-msvc')) { throw "Unsupported target: $target" }
    $source = Join-Path $targetDirectory 'release/jdeck.exe'
    $shim = Join-Path $targetDirectory "$target/release/jdeck-shim.exe"
    $cli = Join-Path $targetDirectory "$target/release/jdeck-cli.exe"
    if (-not (Test-Path -LiteralPath $source -PathType Leaf) -or -not (Test-Path -LiteralPath $shim -PathType Leaf) -or -not (Test-Path -LiteralPath $cli -PathType Leaf)) { throw 'Run package-portable.ps1 -Build first.' }
    # Single quotes inside the JS snippet survive the native command-line quoting on Windows PowerShell 5.1.
    $check = "import { verifyLauncher } from './scripts/bundle-utils.mjs'; for (const file of process.argv.slice(1,4)) verifyLauncher(file,process.argv[4]);"
    & node --input-type=module -e $check $source $shim $cli $target
    if ($LASTEXITCODE -ne 0) { throw 'Native executable architecture verification failed.' }
    if ((Get-FileHash -LiteralPath $shim -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath 'src-tauri/binaries/jdeck-shim' -Algorithm SHA256).Hash) { throw 'Release Shim is stale.' }
    if ((Get-FileHash -LiteralPath $cli -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath 'src-tauri/binaries/jdeck-cli' -Algorithm SHA256).Hash) { throw 'Release CLI is stale.' }
    $version = (Get-Content -LiteralPath package.json -Raw -Encoding utf8 | ConvertFrom-Json).version
    $hash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.Substring(0,12).ToLowerInvariant()
    $name = "JDeck_${version}_${target}_portable_${hash}"
    if ($IncludeSource) { $name += '_with_source' }
    $directory = Join-Path $projectRoot "output/portable/$name"
    New-Item -ItemType Directory -Path $directory -Force | Out-Null
    # Only generated files at a fresh content-addressed destination are written.
    Copy-Item -LiteralPath $source -Destination (Join-Path $directory 'JDeck.exe')
    Copy-Item -LiteralPath $shim -Destination (Join-Path $directory 'jdeck-shim')
    # Keep the CLI source beside jdeck-shim; the GUI atomically deploys it as data/profile/shims/jdeck.exe.
    Copy-Item -LiteralPath $cli -Destination (Join-Path $directory 'jdeck-cli')
    Copy-Item -LiteralPath LICENSE -Destination (Join-Path $directory 'LICENSE')
    $launcher = @('@echo off','setlocal','set "JDECK_HOME=%~dp0data\profile"','set "WEBVIEW2_USER_DATA_FOLDER=%~dp0data\webview"','start "" "%~dp0JDeck.exe"','endlocal') -join "`r`n"
    [IO.File]::WriteAllText((Join-Path $directory 'Start-JDeck.cmd'),$launcher+"`r`n",[Text.ASCIIEncoding]::new())
    $readme = @'
JDeck portable release

Extract this entire folder to a writable local directory. Double-click Start-JDeck.cmd.
JDeck.exe, jdeck-shim and jdeck-cli must stay together. WebView2 Runtime is required.
Configuration and WebView data stay in data/ beside the application.
Scan or import your installed JDKs and select a default version.
Use Open Java CMD in Installed to open a shell connected to this profile.
After activation, data/profile/shims/jdeck.exe provides ls, current, use, local, projects and doctor.
Ordinary existing CMD windows need their PATH connected once before hot switching.
Closing the main window may leave JDeck in the tray; use tray Quit to exit completely.

This is a Windows portable Release build, not an NSIS/MSI installer.
Native system integration, installer and macOS/arm64 acceptance remain separately tracked.
No JDK, personal profile, user PATH change or private credentials are included.
'@
    [IO.File]::WriteAllText((Join-Path $directory 'README.txt'),$readme,[Text.UTF8Encoding]::new($false))
    if ($IncludeSource) {
        $roots = @('src','src-tauri','crates','scripts','tests','plan','.github','.cargo')
        $files = @($roots | ForEach-Object { Get-ChildItem -LiteralPath (Join-Path $projectRoot $_) -Recurse -File })
        $files += @('Cargo.toml','Cargo.lock','package.json','package-lock.json','README.md','LICENSE','tsconfig.json','vite.config.ts','index.html','components.json','.gitignore') | ForEach-Object { Get-Item -LiteralPath (Join-Path $projectRoot $_) }
        foreach ($file in $files) {
            $relative = $file.FullName.Substring($projectRoot.Length+1)
            if (($relative -split '[\\/]') | Where-Object { $_ -in @('binaries','gen','node_modules','target') }) { continue }
            $destination = Join-Path (Join-Path $directory 'source') $relative
            New-Item -ItemType Directory -Path (Split-Path -Parent $destination) -Force | Out-Null
            Copy-Item -LiteralPath $file.FullName -Destination $destination
        }
    }
    $payload = Get-ChildItem -LiteralPath $directory -File -Recurse | Where-Object { $_.Name -ne 'manifest.json' } | ForEach-Object {
        @{ path=$_.FullName.Substring($directory.Length+1).Replace('\','/'); bytes=$_.Length; sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() }
    }
    $manifest = @{ version=$version; target=$target; configuration='release'; installer=$false; includes_source=[bool]$IncludeSource; files=@($payload) }
    [IO.File]::WriteAllText((Join-Path $directory 'manifest.json'),($manifest | ConvertTo-Json -Depth 6),[Text.UTF8Encoding]::new($false))
    $archive = Join-Path (Split-Path -Parent $directory) "$name.zip"
    Compress-Archive -Path (Join-Path $directory '*') -DestinationPath $archive -Force
    Write-Output "Portable release: $archive"
    Write-Output "SHA-256: $((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant())"
} finally { Pop-Location }
