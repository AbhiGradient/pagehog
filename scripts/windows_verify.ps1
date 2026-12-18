$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

function Step($name, [scriptblock]$body) {
    Write-Host "== $name"
    & $body
    if ($LASTEXITCODE -ne 0) { throw "$name failed" }
}

Step 'rust toolchain' { rustc --version; cargo --version }
Step 'node toolchain' { node --version; npm --version }
Step 'cargo test workspace' { cargo test --workspace --locked }
Step 'npm ci' { npm ci }
Step 'frontend typecheck' { npm run typecheck }
Step 'frontend tests' { npm test }
Step 'frontend build' { npm run build }
Step 'monochrome check' { python scripts/check_monochrome.py }
Step 'offline static check' { python scripts/check_offline.py }
Step 'tauri build' { npm run tauri -- build }

Write-Host 'Automated steps finished. Now complete docs/WINDOWS_TEST_CHECKLIST.md by hand.'
