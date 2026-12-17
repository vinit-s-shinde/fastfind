# Winget manifest template

This directory contains a three-file winget manifest template for
`VinitShinde.ripseek`.

Before submitting to [winget-pkgs](https://github.com/microsoft/winget-pkgs):

1. Publish the matching `v1.0.1` GitHub Release with `ripseek.exe` attached, or
   update `PackageVersion` and `InstallerUrl` in all three files for the new
   version.
2. Replace `InstallerSha256` in `VinitShinde.ripseek.installer.yaml` with the
   SHA256 of the release asset:
   `Get-FileHash .\ripseek.exe -Algorithm SHA256`
3. Validate and test locally:

   ```powershell
   winget validate --manifest packaging/winget
   winget install --manifest packaging/winget
   ```

4. Copy the files into
   `manifests/v/VinitShinde/ripseek/<version>/` in the winget-pkgs repository
   and open a pull request.
