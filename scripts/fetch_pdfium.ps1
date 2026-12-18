$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = 'chromium/8125'
$url = "https://github.com/bblanchon/pdfium-binaries/releases/download/$version/pdfium-win-x64.tgz"
$work = Join-Path ([System.IO.Path]::GetTempPath()) ('pagehog-pdfium-' + [guid]::NewGuid().ToString('N'))
$archive = Join-Path $work 'pdfium-win-x64.tgz'
$target = Join-Path $root 'src-tauri\resources'
New-Item -ItemType Directory -Path $work | Out-Null
New-Item -ItemType Directory -Force -Path $target | Out-Null
try {
    Invoke-WebRequest -Uri $url -OutFile $archive
    Write-Host ('Archive SHA256: ' + (Get-FileHash -Algorithm SHA256 $archive).Hash)
    tar -xzf $archive -C $work
    $dll = Join-Path $work 'bin\pdfium.dll'
    if (-not (Test-Path $dll)) { throw 'bin\pdfium.dll was not found in the archive.' }
    Copy-Item $dll (Join-Path $target 'pdfium.dll') -Force
    $recorded = '4b0dec92555d69437bef0df37be630181ab3e83a6823ca264ede355a4f2ef994'
    $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $target 'pdfium.dll')).Hash.ToLower()
    Write-Host ('pdfium.dll SHA256: ' + $actual)
    if ($actual -eq $recorded) { Write-Host 'Matches the checksum recorded in DEPENDENCIES.md.' }
    else { Write-Warning 'Differs from the checksum recorded in DEPENDENCIES.md. Verify the release before trusting it.' }
    Write-Host ('Installed to ' + $target)
}
finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
