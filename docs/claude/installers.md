# Installers, and installing R / RStudio from the app

Two separate things, both added 2026-12-18 at pde's request ("both"):

1. **r's own installers** - ported from ~/Projects/ldap (read its
   `docs/claude/installers.md` for the full reasoning and traps; only what
   differs is here).
2. **The app installs R and RStudio** for the person using it
   (`backend/src/install.rs`, `frontend/fro/src/components/installer.rs`).

What a user gets is `docs/install.md`, shipped inside every installer.

## r's installers

Same run model as ldap: per user everywhere (systemd user unit `r.service`;
Windows: MSI per machine, HKLM Run value at every logon, windowless exe that
opens the page when started by hand). Settings file `~/.config/r/env` /
`%APPDATA%\r\env`, read by the binary itself (`envfile.rs`; no
machine-wide file - ldap had one only for its bundled servers).

| recipe | output in `dist/out/` |
|---|---|
| `just dist-linux` | `.deb`, `.rpm` (signed), `.pkg.tar.zst`, per-user tarball |
| `just dist-windows` | `.zip` (exe + `web/`) |
| `scripts\build-msi.ps1` (Windows) | `.msi` from that zip, WiX 5.0.2, `dist/windows/r.wxs` |
| `just dist` | both plus SHA256SUMS |

Flake packages `r-app-ui`, `r-app-static` (musl), `r-app-windows`,
`r-app`; `cargoDeps` hash must be refreshed whenever Cargo.lock changes
(set `lib.fakeHash`, build, paste). The rpm is signed with **ldap's** package key
(pde's choice): private half `~/.local/share/ldap-app/signing/private.asc`
(made by ldap's `just signing-key`), public half copied to
`dist/linux/r-app.asc`; its name reads "ldap-app packages".

Differences from ldap:
- The MSI uses WiX's standard `WixUI_InstallDir` (licence page:
  `dist/windows/License.rtf`) instead of ldap's custom wizard, and has no
  optional components. Its UpgradeCode is r's own, fixed forever.
- The MSI installs in `Program Files\r-app` and Start menu folder `r-app`,
  never `r`: Windows ignores case, and R itself installs in
  `Program Files\R` and Start menu folder `R`.
- `.github/workflows/windows.yml` (from ldap's): zip on ubuntu, MSI on
  windows, `scripts/test-msi.ps1` (silent install, upgrade, uninstall on
  the runner; not for a PC in use). A `v*` tag attaches the Windows files to
  a draft release; publish it by hand. The README's Windows links are
  `releases/latest/download/r-x64.msi` and `r-windows-x64.zip`, so every
  published release must carry both.
- No VM test of the NixOS module yet, no release recipe for the Linux files.
- **No sandboxing on any unit** (`NoNewPrivileges` and friends): "Install
  R" runs pkexec from inside the unit, and a setuid program inherits the
  unit's restrictions (seen with nixdash's pkexec).
- `process_group(0)` (RStudio start) is `#[cfg(unix)]`: it does not exist
  on Windows and broke the windows build.

## Installing R and RStudio from the app

One plan per (OS family, program), `install::plan`: a script ("auto") or a
link ("manual"). RStudio's job runs R's script first when R is missing.
Linux scripts run under `pkexec sh -c` (the setuid wrapper
`/run/wrappers/bin/pkexec` first, for NixOS) unless already root; NixOS
uses `nix profile install` (no root); Windows runs `winget` directly
(CREATE_NO_WINDOW), the installers raise UAC themselves. winget.exe is looked up
in `%LOCALAPPDATA%\Microsoft\WindowsApps` too (`winget_exe`): the copy the
MSI starts has only the machine's PATH, which lacks that folder. One job at a
time, output kept in memory (last 400 lines), polled by the page every 2 s.

Program lookup (`install::find_program`, also used by the RStudio start
endpoint) searches PATH and then the places installers put things that a
user service's PATH misses: `~/.nix-profile/bin`,
`/etc/profiles/per-user/$USER/bin`, `/usr/lib/rstudio`, and on Windows
`Program Files\RStudio` and `Program Files\R\R-*\bin`.

NixOS RStudio (pde, 2026-12-18): the desktop app's Electron is marked
insecure and cache.nixos.org has no prebuilt copy (allowing insecure meant
compiling Electron: hours, OOM on this 7.6 GB box). So NixOS installs
`nixpkgs#rstudio-server` (prebuilt, `--max-jobs 0`) and `rstudio_server.rs`
runs `rserver` as the user: `--www-address=127.0.0.1 --auth-none=1
--server-user=$USER`, data in `$XDG_DATA_HOME/r/rstudio-server`. Tested
end to end. Gotchas: the data dir must be short (Unix socket paths, 108
bytes; a long one dies with "File name too long", logged only to the
journal as `-t rserver`); with `--server-daemonize=0` it writes no pid file;
curl needs a full Chrome User-Agent or it gets "Browser Not Supported".
`/api/rstudio` reports `kind: server` + `url`; the page opens a blank tab
in the click handler and points it at the url after start (a tab opened
after the await is blocked as a popup). The `warning`/`Fallback` machinery
in `Plan` stays for other systems; NixOS no longer uses it. Test NixOS installs with HOME *and* all XDG_* dirs moved:
HOME alone still wrote to the real profile's location.

Posit's "latest" links (checked 2026-12-18): `.../desktop/jammy/rstudio-latest-amd64.deb`
(Debian 12+/Ubuntu 22.04+), `.../desktop/rhel9/rstudio-latest-x86_64.rpm`
(also Fedora). `bookworm` and `opensuse15` answer 404: openSUSE gets R
only, RStudio as a link; Arch likewise (RStudio is AUR-only).
Minimal Debian/Ubuntu have neither curl nor wget: the script installs curl
first. Arch uses `pacman -Syu` (a fresh or stale package database fails
with "target not found"; syncing without upgrading is unsupported there).

`just test-r-install [distro]` (scripts/test-r-install.sh) does it for real
per distribution: container from the base image, this box's /nix/store
mounted read-only so `target/debug/r-backend` runs unchanged as root, POST
/api/install/{rstudio|r}, poll, check R/RStudio found. Port 3493.
