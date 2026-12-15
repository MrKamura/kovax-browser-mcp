# Download a GitHub Release asset (preferred over Actions artifacts — better for Chrome).
# Usage:
#   pwsh scripts/download-release.ps1 -Tag v1.1.0
#   pwsh scripts/download-release.ps1 -Tag v1.1.0 -InstallDir "$env:USERPROFILE\.local\kovax-mcp"
# Requires: gh

param(
    [Parameter(Mandatory = $true)][string]$Tag,
    [string]$Repo = "MrKamura/kovax-mcp",
    [string]$InstallDir = "$env:USERPROFILE\.local\kovax-mcp",
    [string]$Pattern = "*windows*"
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$tmp = Join-Path $env:TEMP ("kovax-rel-" + [guid]::NewGuid().ToString("n"))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
try {
    gh release download $Tag -R $Repo -p $Pattern -D $tmp
    Get-ChildItem $tmp -Recurse -File | ForEach-Object {
        Copy-Item $_.FullName (Join-Path $InstallDir $_.Name) -Force
    }
    # Expand zip if present
    Get-ChildItem $InstallDir -Filter "*windows*.zip" | ForEach-Object {
        Expand-Archive $_.FullName -DestinationPath $InstallDir -Force
    }
    $exe = Get-ChildItem $InstallDir -Filter "kovax-mcp-*-windows-x86_64.exe" | Select-Object -First 1
    if ($exe) {
        Copy-Item $exe.FullName (Join-Path $InstallDir "kovax-mcp.exe") -Force
    }
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host "Installed into $InstallDir"
Get-ChildItem $InstallDir | Format-Table Name, Length
Write-Host "Verify: compare .sha256 — see docs/download-and-trust.md"
