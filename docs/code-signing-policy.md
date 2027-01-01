# Code signing policy

**Status:** Windows releases are not signed yet. Marco is applying to the
SignPath Foundation program for open source projects. This page describes how
signing works from the first signed release, and the release notes will say
which one that is.

Free code signing provided by [SignPath.io](https://signpath.io), certificate
by [SignPath Foundation](https://signpath.org).

## What is signed

- `marco.exe`, in the installer, the Linux tarball channel and the update
  channel.
- The Windows installer, `Marco-<version>-x64-setup.exe`.

Only files built from this repository by its
[release workflow](../.github/workflows/release.yml) on GitHub-hosted runners
are submitted for signing. Windows shows SignPath Foundation as the publisher
of signed files. Linux packages are outside this policy.

Every release also includes `SHA256SUMS`. The built-in updater separately
checks an Ed25519 signature before it installs a version.

## Team roles

- **Committers and reviewers:** [Javier Cordero](https://github.com/javicordero).
  Changes from other contributors arrive as pull requests and are reviewed
  before they are merged.
- **Approvers:** [Javier Cordero](https://github.com/javicordero). Each release
  is approved by hand before it is signed.

## Privacy policy

Marco has no accounts, telemetry or crash reporting, and its author runs no
server that receives data from it. Pictures stay on the computer. Text
recognition runs locally; recognized text is kept in memory and is not written
to disk. It connects to other systems only for this:

- **Updates.** Copies installed with the Windows installer, or per user from
  the Linux tarball, can check GitHub for a new version and download it when
  there is one. The `.deb` and `.rpm` update by installing the new package,
  and the AppImage with AppImageUpdate or by downloading the new file.

These requests carry no pictures, recognized text or identifiers created by
Marco. As with any connection, GitHub sees your IP address and handles its
part under the
[GitHub Privacy Statement](https://docs.github.com/site-policy/privacy-policies/github-privacy-statement).

## Changes to your system

The Windows installer works per user, without administrator rights, and does
not change the default image viewer. Uninstall Marco from **Settings → Apps →
Installed apps**. On Linux, the tarball installer can register Marco as the
default viewer when asked; uninstalling removes that registration.

## Report a problem

If a signed file looks wrong or behaves unexpectedly, open an
[issue](https://github.com/javicordero/marco/issues).
