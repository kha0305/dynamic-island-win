# Security Policy

## Supported Versions
Only the latest release on the `main` branch (`v0.4.x`) is actively maintained and receives security fixes.

## Code Signing Verification
Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

Official Windows binaries (`win-dynamic-island.exe` and `WinDynamicIsland-Setup.exe`) published on [GitHub Releases](https://github.com/kha0305/dynamic-island-win/releases) include SHA-256 checksums (`.sha256`) and, once signed, a valid Authenticode signature issued to **SignPath Foundation**.

Verify integrity and digital signature via PowerShell:
```powershell
Get-FileHash .\WinDynamicIsland-Setup.exe -Algorithm SHA256
Get-AuthenticodeSignature .\WinDynamicIsland-Setup.exe | Format-List Status, SignerCertificate
```

## Reporting a Vulnerability
If you discover a security vulnerability, unexpected privilege escalation, or a tampered/invalidly signed binary:
1. Do not publish exploit details publicly before a fix is available.
2. Report it via [GitHub Security Advisories](https://github.com/kha0305/dynamic-island-win/security/advisories/new) or contact the maintainer at `baokha0305@gmail.com`.
3. Include the version number, reproduction steps, and SHA-256 hash of any affected binary.
