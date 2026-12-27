# WITRN K2 Tool - Build Script
# Usage: .\build.ps1
# Optional: .\build.ps1 -Nightly  (启用实验性 rustc 并行前端 / lld / share-generics)

param(
    [switch]$Nightly
)

$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

$ProjectDir = $PSScriptRoot
$LogFile = "$ProjectDir\build.log"
$StartTime = Get-Date

[System.IO.File]::WriteAllText($LogFile, "", [System.Text.Encoding]::UTF8)

function Write-Step {
    param([string]$Step, [string]$Total, [string]$Text)
    Write-Host ""
    Write-Host "[$Step/$Total] " -NoNewline -ForegroundColor DarkCyan
    Write-Host $Text -ForegroundColor Yellow
    $line = "[" + (Get-Date -Format "HH:mm:ss") + "] [$Step/$Total] $Text"
    $line | Add-Content $LogFile -Encoding UTF8
}

function Write-OK {
    param([string]$Text)
    Write-Host "  OK  " -NoNewline -ForegroundColor Green
    Write-Host $Text -ForegroundColor Gray
    $line = "[" + (Get-Date -Format "HH:mm:ss") + "]   OK: $Text"
    $line | Add-Content $LogFile -Encoding UTF8
}

function Write-Fail {
    param([string]$Text)
    Write-Host "  FAIL " -NoNewline -ForegroundColor Red
    Write-Host $Text -ForegroundColor Gray
    $line = "[" + (Get-Date -Format "HH:mm:ss") + "]   FAIL: $Text"
    $line | Add-Content $LogFile -Encoding UTF8
}

function Log-Output {
    param([string[]]$Lines)
    foreach ($line in $Lines) {
        if ($null -ne $line) { $line | Add-Content $LogFile -Encoding UTF8 }
    }
}

# Title
Write-Host ""
Write-Host "  ========================================" -ForegroundColor Cyan
Write-Host "        WITRN K2 Tool  Build Script" -ForegroundColor Cyan
Write-Host "  ========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "  Project : $ProjectDir" -ForegroundColor DarkGray
Write-Host "  Log     : $LogFile" -ForegroundColor DarkGray
Write-Host "  Time    : $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" -ForegroundColor DarkGray

$header = "========================================" + "`r`n" +
          "  WITRN K2 Tool Build Log" + "`r`n" +
          "  Time: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" + "`r`n" +
          "========================================"
$header | Add-Content $LogFile -Encoding UTF8

$TotalSteps = 4

# 1. npm install
Write-Step "1" $TotalSteps "npm install"
$stepStart = Get-Date
$npmOut = & cmd /c "npm install 2>&1" | Out-String
$npmOut | Add-Content $LogFile -Encoding UTF8
if ($LASTEXITCODE -ne 0) {
    Write-Fail "npm install failed"
    Write-Host $npmOut
    exit 1
}
$pkgMatch = [regex]::Match($npmOut, "added (\d+) packages")
if ($pkgMatch.Success) { $pkgCount = $pkgMatch.Groups[1].Value } else { $pkgCount = "?" }
$stepTime = [math]::Round(((Get-Date) - $stepStart).TotalSeconds, 1)
Write-OK "$pkgCount packages ($stepTime s)"

# 2. TypeScript check
Write-Step "2" $TotalSteps "TypeScript check"
$stepStart = Get-Date
$tscOut = & cmd /c "npx vue-tsc --noEmit 2>&1" | Out-String
$tscOut | Add-Content $LogFile -Encoding UTF8
if ($LASTEXITCODE -ne 0) {
    Write-Fail "TypeScript check failed"
    Write-Host $tscOut
    exit 1
}
$stepTime = [math]::Round(((Get-Date) - $stepStart).TotalSeconds, 1)
Write-OK "No errors ($stepTime s)"

# 3. Vite build
Write-Step "3" $TotalSteps "Vite build"
$stepStart = Get-Date
$viteOut = & cmd /c "npx vite build 2>&1" | Out-String
$viteOut | Add-Content $LogFile -Encoding UTF8
if ($LASTEXITCODE -ne 0) {
    Write-Fail "Vite build failed"
    Write-Host $viteOut
    exit 1
}
$viteTime = [math]::Round(((Get-Date) - $stepStart).TotalSeconds, 1)
$chunkCount = ([regex]::Matches($viteOut, "\.js\s")).Count
Write-OK "$chunkCount modules ($viteTime s)"

# 4. Cargo build
Write-Step "4" $TotalSteps "Cargo build (release)"
Write-Host "  First build may take several minutes..." -ForegroundColor DarkGray
$stepStart = Get-Date

# 自动启用内置 rust-lld 链接器（无需额外安装，兼容 stable）
$rustcArgs = @()
if ($Nightly) { $rustcArgs += "+nightly" }
$rustcArgs += @("--print", "sysroot")
$sysroot = (& rustc @rustcArgs 2>$null | Out-String).Trim()
if ($sysroot) {
    $rustLld = Join-Path $sysroot "lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe"
    if (Test-Path $rustLld) {
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = $rustLld
        Write-Host "  Using linker: rust-lld.exe" -ForegroundColor DarkGray
    }
}

# 若安装了 sccache 自动启用编译缓存
if (Get-Command sccache -ErrorAction SilentlyContinue) {
    $env:RUSTC_WRAPPER = "sccache"
    Write-Host "  Using cache : sccache" -ForegroundColor DarkGray
}

# 实验性 nightly 并行前端与泛型共享
if ($Nightly) {
    $env:RUSTFLAGS = "-Z threads=0 -Z linker-features=+lld -Z share-generics=y"
    Write-Host "  Experimental: -Z threads=0 -Z linker-features=+lld -Z share-generics=y" -ForegroundColor DarkGray
}

Push-Location "$ProjectDir\src-tauri"
$cargoCmd = if ($Nightly) { "cargo +nightly build --release 2>&1" } else { "cargo build --release 2>&1" }
$cargoOut = & cmd /c $cargoCmd | Out-String
Pop-Location
$cargoOut | Add-Content $LogFile -Encoding UTF8
if ($LASTEXITCODE -ne 0) {
    Write-Fail "Cargo build failed"
    Write-Host $cargoOut
    exit 1
}
$warnCount = ([regex]::Matches($cargoOut, "warning:")).Count
$stepTime = [math]::Round(((Get-Date) - $stepStart).TotalSeconds, 1)
$stepMin = [math]::Floor($stepTime / 60)
$stepSec = [math]::Round($stepTime % 60, 0)
if ($stepMin -gt 0) {
    Write-OK "$warnCount warnings ($stepMin m $stepSec s)"
} else {
    Write-OK "$warnCount warnings ($stepTime s)"
}

# Done
$totalTime = "{0:mm\:ss}" -f ((Get-Date) - $StartTime)
$footer = "`r`n[" + (Get-Date -Format "HH:mm:ss") + "] Build complete  Total: $totalTime"
$footer | Add-Content $LogFile -Encoding UTF8

Write-Host ""
Write-Host "  ========================================" -ForegroundColor Cyan
Write-Host "           BUILD COMPLETE" -ForegroundColor Green
Write-Host "  ========================================" -ForegroundColor Cyan
Write-Host ""

$exe = "$ProjectDir\src-tauri\target\release\k2-tool.exe"
if (Test-Path $exe) {
    $sizeMB = [math]::Round((Get-Item $exe).Length / 1MB, 1)
    Write-Host "  Output : " -NoNewline -ForegroundColor DarkGray
    Write-Host $exe -ForegroundColor White
    Write-Host "  Size   : " -NoNewline -ForegroundColor DarkGray
    Write-Host "$sizeMB MB" -ForegroundColor White
}
Write-Host "  Time   : " -NoNewline -ForegroundColor DarkGray
Write-Host $totalTime -ForegroundColor White
Write-Host "  Log    : " -NoNewline -ForegroundColor DarkGray
Write-Host $LogFile -ForegroundColor White
Write-Host ""
