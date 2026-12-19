# Installing r

r is a web app that teaches the R language to beginners. It runs **per
user**: each user who wants it runs their own copy, which serves the page
on <http://127.0.0.1:3400> (loopback only).

On its Rstudio page the app can also **install R and RStudio** for you,
with your system's own package manager, when they are missing. See
[Installing R and RStudio from the app](#installing-r-and-rstudio-from-the-app).

| system | installer | for whom |
|---|---|---|
| Debian, Ubuntu | `r-app_<version>-1_amd64.deb` | all users, each opts in |
| Fedora, RHEL, Rocky, Alma, openSUSE | `r-app-<version>-1.x86_64.rpm` | all users, each opts in |
| Arch | `r-app-<version>-1-x86_64.pkg.tar.zst` | all users, each opts in |
| any Linux with systemd, NixOS included | `r-app-<version>-x86_64-linux.tar.gz` | one user, no root |
| NixOS, Home Manager | the flake's `nixosModules.default` / `homeManagerModules.default` | all users / one user |
| Windows 10, 11 | `r-<version>-x64.msi` | every user, started at logon |
| Windows, without installing | `r-<version>-windows-x64.zip` | one user |

## Debian / Ubuntu

```sh
sudo apt install ./r-app_<version>-1_amd64.deb
systemctl --user daemon-reload
systemctl --user enable --now r.service
```

## Fedora / RHEL / openSUSE

```sh
sudo rpm --import r-app.asc                          # once: the packages' signing key
sudo dnf install ./r-app-<version>-1.x86_64.rpm      # openSUSE: sudo zypper install ./…
systemctl --user daemon-reload
systemctl --user enable --now r.service
```

The `.rpm` is signed; `r-app.asc`, published beside it, is the key.
Fedora's `rpm -i` refuses a package whose key is not imported (`NOKEY`),
so import it first.

## Arch

```sh
sudo pacman -U r-app-<version>-1-x86_64.pkg.tar.zst
systemctl --user daemon-reload
systemctl --user enable --now r.service
```

With any of the three packages, an administrator can start it for every
user at login instead: `sudo systemctl --global enable r.service`.
Files: `/usr/lib/r-app/` (program and page), `/usr/bin/r-backend`,
`/usr/lib/systemd/user/r.service`.

## Any Linux, one user, no root (tarball)

```sh
tar xzf r-app-<version>-x86_64-linux.tar.gz
cd r-app-<version>-x86_64-linux
./install.sh                 # upgrade: the same with the newer tarball
./install.sh --uninstall     # remove; settings and logs stay
```

It installs to `~/.local/lib/r/` and `~/.config/systemd/user/r.service`
and starts the service. The program is a static binary, so this works on
NixOS too.

## NixOS

In the system flake:

```nix
inputs.r.url = "git+file:///path/to/r";      # or the repository's git URL

# in the NixOS configuration
imports = [ inputs.r.nixosModules.default ];
services.r-app.enable = true;
services.r-app.settings = {                  # optional, nothing secret
  R_APP_LISTEN = "127.0.0.1:3401";
};
```

`nixos-rebuild switch`, then each user's systemd starts `r.service` at
login. For one user only, use `homeManagerModules.default` in Home Manager
with the same options. `settings` refuses any name containing `PASSWORD` or
`SECRET`, because the Nix store is readable by everyone.

## Windows

Run `r-<version>-x64.msi` (administrator). Its wizard shows the licence,
asks where to install - `C:\Program Files\r-app\` unless you change it; an
upgrade offers the folder used before - and installs. It starts the app
right away and opens its page in your browser, and from then on starts it
for every user at logon, without a window. The app has no window of its
own; starting `r-backend.exe` again opens the page of the copy already
running. **Start menu → r-app → R** opens the page. Upgrade: run the newer
MSI. Remove: *Settings → Apps*.

Unattended: `msiexec /i r-<version>-x64.msi /qn [INSTALLFOLDER=D:\Apps\r\]`.

Without installing: unzip `r-<version>-windows-x64.zip` anywhere and start
`r-backend.exe`: it opens the page, as does `R.url`. To start it at logon
without opening the browser, put a shortcut to `r-backend.exe serve` in
`shell:startup`.

## Installing R and RStudio from the app

When R or RStudio is missing, the Rstudio page shows an **Install** button
for each. RStudio needs R, so installing RStudio installs R first when it
is missing. The app uses the system's own package manager:

| system | R | RStudio | asks for |
|---|---|---|---|
| Windows | winget (`RProject.R`) | winget (`Posit.RStudio`) | Windows' own approval prompt |
| Debian, Ubuntu | `apt-get install r-base` | Posit's newest `.deb` | your password (pkexec) |
| Fedora | `dnf install R` | Posit's newest RHEL 9 `.rpm` | your password (pkexec) |
| RHEL, Rocky, Alma | `dnf install R` from EPEL (CRB on) | Posit's newest RHEL 9 `.rpm` | your password (pkexec) |
| openSUSE | `zypper install R-base` | a link to Posit's page: no openSUSE build any more | your password (pkexec) |
| Arch | `pacman -Syu r` - this also updates the rest of the system, as Arch requires | a link to the AUR: pacman cannot install from it | your password (pkexec) |
| NixOS | `nix profile install nixpkgs#R` | `nix profile install nixpkgs#rstudio-server`, download only (see below) | nothing (your own profile) |

On Linux the password dialog comes from your desktop's polkit agent; a
system without pkexec shows the command to run in a terminal instead.
**RStudio on NixOS:** the app installs RStudio Server, not the desktop app.
nixpkgs marks the desktop app's Electron as insecure and has no ready-made
copy of it, while RStudio Server is prebuilt and needs no root and no change
to `configuration.nix`. **Start RStudio** runs it as you, on
`http://127.0.0.1:8787` only, and opens it in a new browser tab: the same
RStudio, in the browser instead of its own window. It skips RStudio's login
page, which is safe because nothing off this computer can reach it. Its
files are kept in `~/.local/share/r/rstudio-server`.

Windows needs winget (*App Installer*, part of Windows 10 1809 and later
and of Windows 11). The page shows the installer's output while it runs.

## Settings

Every setting is an environment variable. The program reads them from a
settings file, which it writes from a commented template on first start:

| system | settings file | logs |
|---|---|---|
| Linux, NixOS | `~/.config/r/env` (or `$XDG_CONFIG_HOME/r/env`), mode 600 | the user journal: `journalctl --user -u r` |
| Windows | `%APPDATA%\r\env` | `%LOCALAPPDATA%\r\logs\backend.log` |

Edit it, then restart the app: `systemctl --user restart r.service` on
Linux; on Windows end `r-backend.exe` in Task Manager and start it from the
Start menu folder (or log off and on). A variable already set in the
environment wins over the file. `r-backend print-env-template` prints the
full list with explanations; `r-backend init-config` writes the file if it
is missing and prints where it is.

Only one copy can listen on a port: on a machine where several users are
logged on at once (a terminal server), give each user their own
`R_APP_LISTEN`, e.g. `127.0.0.1:3401`.
