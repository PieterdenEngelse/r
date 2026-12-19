# r

A web app that teaches the R language to beginners. Each page covers one
topic, such as data types, functions, graphics or statistics. It shows the
topic as tiles, with an info button for more and examples checked against
real R. The app can also install R and RStudio for you.

r runs on your own computer, one copy per user. Once it is installed, open
<http://127.0.0.1:3400>. Only your own computer can reach it.

## Install

The installers are on the
[Releases page](https://github.com/PieterdenEngelse/r/releases).
`SHA256SUMS` beside them lets you check a download.

| system | download | installs for |
|---|---|---|
| Debian, Ubuntu | `r-app_<version>-1_amd64.deb` | all users, each one turns it on |
| Fedora, RHEL, Rocky, Alma, openSUSE | `r-app-<version>-1.x86_64.rpm` + `r-app.asc` | all users, each one turns it on |
| Arch | `r-app-<version>-1-x86_64.pkg.tar.zst` | all users, each one turns it on |
| NixOS | nothing to download: the flake in this repository | all users, or one user with Home Manager |
| any Linux with systemd | `r-app-<version>-x86_64-linux.tar.gz` | one user, no root needed |
| Windows 10, 11 | [r-x64.msi](https://github.com/PieterdenEngelse/r/releases/latest/download/r-x64.msi) | every user, starts at logon |
| Windows, without installing | [r-windows-x64.zip](https://github.com/PieterdenEngelse/r/releases/latest/download/r-windows-x64.zip) | one user |

### Debian, Ubuntu

```sh
sudo apt install ./r-app_<version>-1_amd64.deb
systemctl --user daemon-reload
systemctl --user enable --now r.service
```

To remove it: `sudo apt remove r-app`.

### Fedora, RHEL, Rocky, Alma, openSUSE

```sh
sudo rpm --import r-app.asc                       # once: the key the package is signed with
sudo dnf install ./r-app-<version>-1.x86_64.rpm   # openSUSE: sudo zypper install ./r-app-<version>-1.x86_64.rpm
systemctl --user daemon-reload
systemctl --user enable --now r.service
```

Import the key first. Without it, Fedora refuses the package (`NOKEY`).
To remove it: `sudo dnf remove r-app` (openSUSE: `sudo zypper remove r-app`).

### Arch

```sh
sudo pacman -U r-app-<version>-1-x86_64.pkg.tar.zst
systemctl --user daemon-reload
systemctl --user enable --now r.service
```

To remove it: `sudo pacman -R r-app`.

The .deb, .rpm and Arch packages all install the program for every user.
With the `systemctl --user` lines above, each user starts their own copy.
An administrator can instead start it for every user at login:
`sudo systemctl --global enable r.service`.

### NixOS

The repository is a flake. Its NixOS module installs the program and a
user service, and every user's copy then starts at login. Add it to the
flake that holds your system configuration:

```nix
{
  inputs.r.url = "github:PieterdenEngelse/r";

  outputs = { nixpkgs, r, ... }: {
    nixosConfigurations.<your-host> = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./configuration.nix
        r.nixosModules.default
        {
          services.r-app.enable = true;
          # Optional. Settings go here, but no passwords.
          # services.r-app.settings.R_APP_LISTEN = "127.0.0.1:3401";
        }
      ];
    };
  };
}
```

Then run `sudo nixos-rebuild switch` and log out and back in, or start it
right away with `systemctl --user start r.service`.

To install it for **one user** with Home Manager, use
`r.homeManagerModules.default`. The options are the same:
`services.r-app.enable = true;`.

**To try it without installing**, run it straight from GitHub. It serves
the page until you press Ctrl+C:

```sh
nix run github:PieterdenEngelse/r
```

`settings` refuses any name that contains `PASSWORD` or `SECRET`, because
everyone can read the Nix store. Put a secret in `~/.config/r/env` instead.
To remove r, delete the lines you added and rebuild.

The tarball below works on NixOS too, if you would rather not use the
flake.

### Any Linux, one user, no root (tarball)

```sh
tar xzf r-app-<version>-x86_64-linux.tar.gz
cd r-app-<version>-x86_64-linux
./install.sh                 # to upgrade, do the same with a newer tarball
./install.sh --uninstall     # to remove it; your settings and logs stay
```

It installs to `~/.local/lib/r/` and starts the service. The program is a
single static binary, so it runs on any distribution.

### Windows

**Download: [r-x64.msi](https://github.com/PieterdenEngelse/r/releases/latest/download/r-x64.msi)** (always the latest version)

Run it; Windows asks for an administrator's approval. The installer is not
signed yet, so Windows may warn about an unknown publisher: choose **More
info → Run anyway**. If Smart App Control is on, Windows may block it
altogether. The wizard shows the licence and asks where to install
(`C:\Program Files\r-app\` by default). The
app then starts and opens its page in your browser. From then on it starts
without a window for every user at logon. To open the page later, use
**Start menu → r-app → R**.

To upgrade, download it again and run it. To remove it, go to **Settings → Apps**.
To install without the wizard:
`msiexec /i r-x64.msi /qn [INSTALLFOLDER=D:\Apps\r\]`.

**Without installing:** unzip
[r-windows-x64.zip](https://github.com/PieterdenEngelse/r/releases/latest/download/r-windows-x64.zip) anywhere and
start `r-backend.exe`. It opens the page.

## Settings

Every setting is an environment variable, read from a settings file. The
app writes this file, with comments, the first time it starts.

| system | settings file | log |
|---|---|---|
| Linux, NixOS | `~/.config/r/env` | `journalctl --user -u r` |
| Windows | `%APPDATA%\r\env` | `%LOCALAPPDATA%\r\logs\backend.log` |

Restart the app after you change the file. On Linux, run
`systemctl --user restart r.service`. On Windows, log off and on.
`r-backend print-env-template` lists every setting with an explanation.

When several users are logged on at the same time, give each one their own
port, for example `R_APP_LISTEN=127.0.0.1:3401`.

[docs/install.md](docs/install.md) has the full details, including how the
app installs R and RStudio on each system. Every installer includes this
file.

## Build from source

You need Nix with flakes. Everything runs inside the dev shell:

```sh
nix develop --command just run            # the backend on 127.0.0.1:3400
nix develop --command just dev-frontend   # the page on :8299, with hot reload
nix develop --command just dist           # every installer, into dist/out/
```

The MSI is built on Windows from the zip with `scripts\build-msi.ps1`.
`CLAUDE.md` lists every recipe.
