# Download a GitHub Release asset (preferred over Actions artifacts — better for Chrome).
# Usage:
#   pwsh scripts/download-release.ps1 -Tag v1.1.1
#   pwsh scripts/download-release.ps1 -Tag v1.1.1 -Window
#   pwsh scripts/download-release.ps1 -Tag v1.1.1 -InstallDir "$env:USERPROFILE\.local\kovax-mcp"
# Requires: gh

param(
    [Parameter(Mandatory = $true)][string]$Tag,
    [string]$Repo = "MrKamura/kovax-mcp",
    [string]$InstallDir = "$env:USERPROFILE\.local\kovax-mcp",
    [switch]$Window
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$tmp = Join-Path $env:TEMP ("kovax-rel-" + [guid]::NewGuid().ToString("n"))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
try {
    if ($Window) {
        gh release download $Tag -R $Repo -p "*windows*window*" -D $tmp
    } else {
        # Slim zip/exe — avoid matching *-window*
        gh release download $Tag -R $Repo -p "*windows-x86_64.zip" -D $tmp
        if (-not (Get-ChildItem $tmp -File -ErrorAction SilentlyContinue)) {
            gh release download $Tag -R $Repo -p "*windows-x86_64.exe" -D $tmp
            gh release download $Tag -R $Repo -p "libEGL.dll" -D $tmp
            gh release download $Tag -R $Repo -p "libGLESv2.dll" -D $tmp
        }
    }
    Get-ChildItem $tmp -Recurse -File | ForEach-Object {
        Copy-Item $_.FullName (Join-Path $InstallDir $_.Name) -Force
    }
    Get-ChildItem $InstallDir -Filter "*windows*.zip" | ForEach-Object {
        Expand-Archive $_.FullName -DestinationPath $InstallDir -Force
    }
    if ($Window) {
        $exe = Get-ChildItem $InstallDir -Filter "kovax-mcp-*-windows-x86_64-window.exe" |
            Sort-Object LastWriteTime -Descending | Select-Object -First 1
    } else {
        $exe = Get-ChildItem $InstallDir -Filter "kovax-mcp-*-windows-x86_64.exe" |
            Where-Object { $_.Name -notmatch '-window\.exe$' } |
            Sort-Object LastWriteTime -Descending | Select-Object -First 1
    }
    if ($exe) {
        Copy-Item $exe.FullName (Join-Path $InstallDir "kovax-mcp.exe") -Force
    }
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host "Installed into $InstallDir"
Get-ChildItem $InstallDir | Format-Table Name, Length
Write-Host "Verify: compare .sha256 — see docs/download-and-trust.md"
if ($Window) {
    Write-Host "Variant: window (set KOVAX_SHOW_WINDOW=1)"
} else {
    Write-Host "Variant: slim (offscreen). Use -Window for visible OS window support."
}
