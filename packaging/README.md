# Packaging

Everything here is generated or maintained by hand and **not published
automatically**. Nothing in this folder is submitted anywhere by CI.

- `windows/openase.iss`: Inno Setup script. The release workflow builds
  `OpenASE-<tag>-windows-x64-setup.exe` from it. Locally:
  `iscc /DAppVersion=0.9.1 packaging\windows\openase.iss` (after `cargo build --release`
  in `rust/`); the setup lands in `dist/`.
  Interactive setup asks before reinstalling the same version or installing it
  in a second scope (current user or all users). The default answer is No.
  Other versions and unattended installations keep the usual setup flow.
- `scoop/openase.json`: Scoop manifest (portable zip).
- `make-manifests.mjs`: writes the winget manifests.

Each release carries a `SHA256SUMS.txt` with the checksum of every package.

## Windows signing

The [release workflow](../.github/workflows/release.yml) supports Microsoft
Artifact Signing. The executable is signed before archiving and packaging,
then the installer is signed. Both signatures and timestamps must validate.
Previews are unsigned. With all three signing settings absent, the workflow
warns and continues unsigned. An incomplete signing configuration fails.

1. Follow the [Microsoft quickstart](https://learn.microsoft.com/azure/artifact-signing/quickstart)
   to register Microsoft.CodeSigning, create an account, validate the publisher
   and create a **Public Trust** certificate profile. Record the account URI,
   account name and profile name.
2. In GitHub, protect the `windows-signing` environment. Allow only release
   tags matching `v*`, restrict who can create those tags and require a release
   reviewer. Keep credentials out of the unsigned `windows-build` environment.
3. Register a single-tenant app in Microsoft Entra ID. Give its service
   principal the [Artifact Signing Certificate Profile Signer role](https://learn.microsoft.com/azure/artifact-signing/tutorial-assign-roles)
   scoped to that profile. Add a federated credential with issuer
   `https://token.actions.githubusercontent.com`, audience
   `api://AzureADTokenExchange` and subject
   `repo:samhan-io@363999233/OpenASE@1448402637:environment:windows-signing`.
   This repository uses [immutable GitHub OIDC subjects](https://docs.github.com/actions/reference/security/oidc).
   Confirm the prefix with `gh api repos/samhan-io/OpenASE/actions/oidc/customization/sub`
   after a transfer or a change to OIDC settings.
4. Add these **repository variables** in GitHub Settings → Secrets and variables
   → Actions → Variables. The account name selects the environment before the
   job starts. No client secret or certificate file is required.

   | Variable | Value |
   | --- | --- |
   | `AZURE_CLIENT_ID` | Application (client) ID |
   | `AZURE_TENANT_ID` | Directory (tenant) ID |
   | `AZURE_SUBSCRIPTION_ID` | Subscription containing the signing account |
   | `AZURE_SIGNING_ENDPOINT` | Regional account URI from the Azure portal |
   | `AZURE_SIGNING_PROFILE` | Public Trust certificate profile name |
   | `AZURE_SIGNING_ACCOUNT` | Signing account name |

5. To test signing without publishing, run **Release** from a reviewed tag
   containing this workflow, supply the same tag as input and uncheck both
   **preview** and **publish**. Verify the subject and timestamp of both
   downloaded executables with `Get-AuthenticodeSignature`.

## Package checks

The release workflow scans the five packages and the binaries extracted from
the portable archives with ClamAV on a GitHub runner. Missing packages, a
failed signature update, a detection or a scanner error block publication.
Use **Scan release packages** to recheck a published tag. A clean result
does not guarantee acceptance by Windows Defender or SmartScreen.

## winget

1. Publish the release, then download its `SHA256SUMS.txt` (the setup URL must be live).
2. Generate the manifests (Node, no dependencies):

   ```
   node packaging/make-manifests.mjs v0.9.1 SHA256SUMS.txt --date 2026-11-09
   ```

   They are written to `packaging/winget/0.9.1/` (package `TSautier.OpenASE`, schema 1.6.0,
   Inno installer, per-user scope). Only the setup is listed; the zip is left to Scoop.
3. Validate and submit, either way:
   - `winget validate packaging/winget/0.9.1`, then `winget install --manifest packaging/winget/0.9.1`
     in a sandbox, then open a PR to [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs)
     adding the files under `manifests/t/TSautier/OpenASE/0.9.1/`; or
   - [wingetcreate](https://github.com/microsoft/winget-create):
     first version `wingetcreate new <setup url>`, later versions
     `wingetcreate update TSautier.OpenASE --version 0.9.1 --urls <setup url> --submit`.

Winget runs the installer silently with Inno's standard switches. Unsigned installers can
trigger SmartScreen warnings in the pipeline's review; signing is described in
`.github/workflows/release.yml` (SignPath).

## Scoop

`scoop/openase.json` has `checkver` (GitHub releases) and `autoupdate` (URL templates and
hash read from `SHA256SUMS.txt`). Update its `version`, `url`, `extract_dir` and `hash`
for the new release (or run `checkver.ps1 -Update` from a bucket checkout), then either:

- open a PR to the [Extras bucket](https://github.com/ScoopInstaller/Extras) adding
  `bucket/openase.json` (they require a notable, stable app and a working `checkver`), or
- keep your own bucket: a repository with a `bucket/` folder containing this file, used with
  `scoop bucket add openase https://github.com/tsautier/scoop-openase` and
  `scoop install openase/openase`.

The `hash` in the committed manifest is a placeholder (zeros) until a release is chosen;
take the zip line from `SHA256SUMS.txt`.

## Settings

Settings live in `%APPDATA%\OpenASE` and are never touched by the installer, the uninstaller
or the package managers, which is why Scoop needs no `persist`.
