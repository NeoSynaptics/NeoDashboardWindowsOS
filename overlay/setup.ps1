# NeoDashboard Setup — Windows
# Run: powershell -ExecutionPolicy Bypass -File setup.ps1

Write-Host "NeoDashboard Windows Setup" -ForegroundColor Cyan
Write-Host "==========================" -ForegroundColor Cyan

# Check Rust
if (-not (Get-Command "rustc" -ErrorAction SilentlyContinue)) {
    Write-Host "Installing Rust..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "$env:TEMP\rustup-init.exe"
    & "$env:TEMP\rustup-init.exe" -y
    $env:PATH += ";$env:USERPROFILE\.cargo\bin"
}
Write-Host "Rust: $(rustc --version)" -ForegroundColor Green

# Check Node.js
if (-not (Get-Command "node" -ErrorAction SilentlyContinue)) {
    Write-Host "ERROR: Node.js not found. Install from https://nodejs.org" -ForegroundColor Red
    exit 1
}
Write-Host "Node: $(node --version)" -ForegroundColor Green

# Install dependencies
Write-Host "Installing dependencies..." -ForegroundColor Yellow
npm install

# Build
Write-Host "Building NeoDashboard..." -ForegroundColor Yellow
npx tauri build

Write-Host ""
Write-Host "Done! The app is at:" -ForegroundColor Green
Write-Host "  src-tauri\target\release\NeoDashboard.exe" -ForegroundColor White
Write-Host ""
Write-Host "Or run in dev mode:" -ForegroundColor Cyan
Write-Host "  npx tauri dev" -ForegroundColor White
