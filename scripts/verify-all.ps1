$ErrorActionPreference = 'Continue'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location $projectRoot
try {
    $steps = @(
        @('npm run check:versions', { npm run check:versions }),
        @('cargo fmt --check', { cargo fmt --check }),
        @('cargo check -p jdeck-core --no-default-features --offline --locked', { cargo check -p jdeck-core --no-default-features --offline --locked }),
        @('cargo clippy --workspace --all-targets --offline --locked -- -D warnings', { cargo clippy --workspace --all-targets --offline --locked -- -D warnings }),
        @('cargo test --workspace --offline --locked', { cargo test --workspace --offline --locked }),
        @('npm run typecheck', { npm run typecheck }),
        @('npm test', { npm test }),
        @('npm run build', { npm run build }),
        @('npm run web:build', { npm run web:build })
    )
    foreach ($step in $steps) {
        Write-Host "==> $($step[0])" -ForegroundColor Cyan
        & $step[1]
        if ($LASTEXITCODE -ne 0) {
            throw "Gate failed: $($step[0]) (exit $LASTEXITCODE)"
        }
    }
    Write-Host "All JDeck verification gates passed." -ForegroundColor Green
} finally {
    Pop-Location
}
