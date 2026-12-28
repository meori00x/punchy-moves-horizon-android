param(
    [Parameter(Mandatory = $false)]
    [string]$HorizonDir = (Join-Path (Split-Path -Parent (Split-Path -Parent $PSScriptRoot)) "Horizon-Android")
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$Dest = Join-Path $HorizonDir "native-mods\punchymoves"

if (-not (Test-Path $HorizonDir)) {
    Write-Host "Horizon-Android checkout not found at: $HorizonDir" -ForegroundColor Red
    Write-Host "Usage: .\tools\dev_build.ps1 -HorizonDir C:\path\to\Horizon-Android"
    exit 1
}

Write-Host "==> Syncing Punchy! Moves into $Dest" -ForegroundColor Cyan
if (Test-Path $Dest) {
    Remove-Item -Recurse -Force $Dest
}
New-Item -ItemType Directory -Force -Path $Dest | Out-Null
Copy-Item (Join-Path $Root "horizon-native.json") $Dest
Copy-Item -Recurse (Join-Path $Root "mixins") $Dest

Write-Host "==> Copied files:" -ForegroundColor Green
Get-ChildItem -Recurse -File $Dest | ForEach-Object { Write-Host "  $($_.FullName)" }

if (Get-Command horizon-mixins -ErrorAction SilentlyContinue) {
    Write-Host "`n==> horizon-mixins found!" -ForegroundColor Green
    Write-Host "Run these commands next:"
    Write-Host "  cd `"$HorizonDir`""
    Write-Host "  horizon-mixins apply --workspace . --mods native-mods/punchymoves/mixins --out target/mixin-stage"
    Write-Host "  cargo check -p horizon-client"
} else {
    Write-Host "`n==> horizon-mixins is not on PATH yet." -ForegroundColor Yellow
    Write-Host "Install the pinned commit from horizon-native.json:"
    Write-Host "  cargo install --git https://github.com/horizon-rust/horizon-mixins --rev 0d6b103c70633d8fd9443d8d0acd3aadaacedb06"
}
