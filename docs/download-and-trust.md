# Downloading binaries safely (Chrome / SmartScreen)

Unsigned Windows `.exe` / `.zip` downloads are often flagged by **Chrome Safe Browsing** (“This file is dangerous”) and sometimes by **Microsoft SmartScreen**. That is a **reputation** signal, not a proof of malware. Kovax CI builds are reproducible from this repository; still verify checksums.

## What actually reduces the warning

| Approach | Effect |
|----------|--------|
| **Authenticode signing** (Azure Artifact Signing / OV cert) | Best fix. Publisher identity builds reputation across releases. ~$10/mo for Azure Trusted Signing after identity check. |
| **GitHub Releases** (`github.com/.../releases/download/...`) | Better than Actions artifact CDN links; still can flag unsigned exe. |
| **`gh` / `curl` / Edge** | Bypass Chrome’s download UI; you still verify SHA-256. |
| Self-signed certificate | Does **not** help end users. |
| Renaming the zip | Does **not** help. |

Chrome Safe Browsing and SmartScreen do **not** read GitHub Attestations. Attestations prove *which CI run* produced the bytes; they do not silence the browser warning.

## One command

The installer downloads the latest Release for this machine, checks the published SHA-256, and prints MCP JSON.

```bash
curl -fsSL https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/scripts/install.sh | bash
```

```powershell
irm https://raw.githubusercontent.com/MrKamura/kovax-browser-mcp/master/scripts/install.ps1 | iex
```

## Recommended install (Windows)

Prefer a **Release** asset, not an Actions “Artifacts” zip:

```powershell
gh release download v1.1.4 -R MrKamura/kovax-browser-mcp -p "*windows-x86_64.zip" -D "$env:USERPROFILE\.local\kovax-mcp-dl"
# Or:
pwsh scripts/download-release.ps1 -Tag v1.1.4
```

Verify:

```powershell
Get-FileHash .\kovax-mcp-*-windows-x86_64.exe -Algorithm SHA256
# Compare to the published .sha256 file on the Release page
```

Keep `libEGL.dll` and `libGLESv2.dll` next to the exe.

Optional provenance (after attestations are enabled on the release workflow):

```powershell
gh attestation verify .\kovax-mcp-1.1.4-windows-x86_64.exe -R MrKamura/kovax-browser-mcp
```

## If Chrome already blocked the file

1. Prefer re-download with `gh` / PowerShell / Edge from the **Release** URL.
2. Or in `chrome://downloads` use **Keep** / **Keep anyway** only if the SHA-256 matches the Release.
3. After the Release URL is stable, report a false positive:  
   https://safebrowsing.google.com/safebrowsing/report_error/

## Enabling code signing in CI (maintainers)

Set repository variable `AZURE_TRUSTED_SIGNING_ENABLED=true` and configure Azure Artifact Signing + GitHub OIDC secrets / variables documented in [`.github/workflows/release.yml`](../.github/workflows/release.yml):

- `AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`
- Variables: `AZURE_TRUSTED_SIGNING_ENDPOINT`, `AZURE_TRUSTED_SIGNING_ACCOUNT`, `AZURE_TRUSTED_SIGNING_PROFILE`

Until that is configured, Windows binaries ship **unsigned** with SHA-256 + attestations.