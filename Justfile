# The one definition of every command for this project, as in ldap and
# glpi-inv. If a command is worth running twice, it belongs here.
#
# `just` lives in the dev shell, so from outside:
#   nix develop --command just <recipe>

default: build

# Build the backend. The frontend is wasm and is built by dx, never by a
# host-target cargo build.
build:
    cargo build

build-release:
    cargo build --release

# Dev server with hot reload on :8299. Needs the backend running (`just run`):
# Dioxus.toml forwards /api to 127.0.0.1:3400.
dev-frontend: css-build
    dx serve --package r-frontend --port 8299

# Regenerate the Tailwind/daisyUI stylesheet. Installs the npm tree if absent.
css-build:
    cd frontend/fro && [ -d node_modules ] || npm install --no-audit --no-fund
    cd frontend/fro && npm run css:build

# Build the wasm bundle. css-build first: class names live in the .rs files,
# so a component edit can make output.css stale without touching any CSS.
build-frontend: css-build
    dx build --package r-frontend

build-frontend-release: css-build
    dx build --release --package r-frontend

build-deploy:
    cargo build --profile deploy

build-frontend-deploy: css-build
    dx build --release --profile deploy --package r-frontend

# Run the backend on :3400.
run:
    cargo run

# The settings the backend would run with.
settings:
    cargo run -q -p r-cli

fmt:
    cargo fmt --all

# Fast checks.
gate:
    cargo fmt --all -- --check
    cargo test

# The above plus clippy. The frontend needs its own line: default-members is
# the backend and the frontend is wasm, so a root clippy never compiles it.
gate-rust: gate
    cargo clippy --all-targets -- -D warnings
    cargo clippy -p r-frontend --target wasm32-unknown-unknown -- -D warnings

# Redraw the picture of every Graphics example (frontend/fro/assets/graphics/
# *.R -> *.png) with real R, ggplot2, the tidyverse, hexbin and quantreg. Fails if an example
# prints, warns or gives a message. Needs network the first time.
graphics-images:
    nix shell --impure --expr 'with import (builtins.getFlake "nixpkgs") {}; rWrapper.override { packages = with rPackages; [ ggplot2 tidyverse hexbin quantreg sf ]; }' --command Rscript --vanilla scripts/graphics-images.R

# Redraw the pictures of the geom_ examples (pages/geoms.rs) from their .R
# files in frontend/fro/assets/geoms, with real R.
geom-images:
    nix shell --impure --expr 'with import (builtins.getFlake "nixpkgs") {}; rWrapper.override { packages = with rPackages; [ ggplot2 sf hexbin ]; }' --command Rscript --vanilla scripts/geom-images.R

# Install binary + bundle to ~/.local/lib/r and restart the user service.
# A copy, not a symlink into target/, so `just clean` cannot reach what runs.
# The bundle lands in web/ beside the binary, where config.rs looks for it.
deploy: build-deploy build-frontend-deploy
    #!/usr/bin/env bash
    set -euo pipefail
    lib=~/.local/lib/r
    mkdir -p "$lib"
    rm -rf "$lib/web.new" "$lib/web.old"
    cp -r target/dx/r-frontend/release/web/public "$lib/web.new"
    if [ -d "$lib/web" ]; then mv "$lib/web" "$lib/web.old"; fi
    mv "$lib/web.new" "$lib/web"
    rm -rf "$lib/web.old"
    if cmp -s target/deploy/r-backend "$lib/r-backend"; then
        if systemctl --user is-active --quiet r.service; then
            echo "backend unchanged: r.service keeps running; new web bundle in place"
        else
            systemctl --user start r.service
            echo "backend unchanged; r.service was not running: started it"
        fi
    else
        # Renamed into place: writing over a running binary is ETXTBSY.
        cp target/deploy/r-backend "$lib/.backend.new"
        mv -f "$lib/.backend.new" "$lib/r-backend"
        systemctl --user restart r.service
        echo "backend changed: restarted r.service"
    fi

# One-time setup of the user service: env file (only if absent), unit,
# enabled at login. Then `just deploy`.
install-service:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p ~/.config/r ~/.config/systemd/user
    if [ ! -e ~/.config/r/env ]; then
        cargo run -q -p r-backend -- print-env-template > ~/.config/r/env
        chmod 600 ~/.config/r/env
        echo "wrote ~/.config/r/env"
    else
        echo "kept the existing ~/.config/r/env"
    fi
    install -m 644 systemd/r.service ~/.config/systemd/user/r.service
    systemctl --user daemon-reload
    systemctl --user enable r.service

# ---------------------------------------------------------------------------
# Installers (docs/install.md says what each one does on the target machine,
# docs/claude/installers.md how they are built). Everything ships from the
# flake's release packages, never from target/: `nix build` sees only what
# git knows, so an untracked file cannot leak into a release.

# Stage the Linux release: static binary, web bundle, install doc.
dist-stage-linux:
    #!/usr/bin/env bash
    set -euo pipefail
    nix build .#r-app -o result-app
    rm -rf dist/stage/linux && mkdir -p dist/stage/linux
    install -m755 result-app/lib/r-app/r-backend dist/stage/linux/r-backend
    cp -r result-app/lib/r-app/web dist/stage/linux/web
    chmod -R u+w dist/stage/linux/web
    cp docs/install.md dist/stage/linux/install.md

# The .rpm is signed with ldap's package key (pde, 2026-12-18: "use the
# fedora ldap key"), made by ldap's `just signing-key`. The private half
# stays in ~/.local/share/ldap-app/signing (owner-only, outside every repo
# and the Nix store); its public half is copied to dist/linux/r-app.asc and
# shipped beside the packages. Its name reads "ldap-app packages".
signing_key := env_var('HOME') / ".local/share/ldap-app/signing/private.asc"

# .deb, .rpm and Arch packages (nfpm) and the per-user tarball, into dist/out.
# `release` is the package release number.
#
# Build the Linux packages and tarball into dist/out.
dist-linux release="1": dist-stage-linux
    #!/usr/bin/env bash
    set -euo pipefail
    v=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
    mkdir -p dist/out
    key={{signing_key}}
    [ -f "$key" ] || { echo "no signing key at $key: run just signing-key in ~/Projects/ldap" >&2; exit 1; }
    for p in deb rpm archlinux; do
        R_APP_VERSION=$v R_APP_RELEASE={{release}} R_APP_SIGNING_KEY=$key \
            nfpm package --config dist/linux/nfpm.yaml --packager $p --target dist/out/
    done
    cp dist/linux/r-app.asc dist/out/
    t=r-app-$v-x86_64-linux; d=dist/stage/$t
    rm -rf "$d" && mkdir -p "$d"
    cp -r dist/stage/linux/r-backend dist/stage/linux/web dist/stage/linux/install.md \
        dist/linux/install.sh dist/linux/r.user.service "$d/"
    tar -C dist/stage --owner=0 --group=0 -czf dist/out/$t.tar.gz $t
    # The same under names without a version, for the README's links
    # (github.com/…/releases/latest/download/<name> needs a name that is
    # the same in every release). Release 1 only: the install tests' 2 is
    # not a release.
    if [ "{{release}}" = 1 ]; then
        cp dist/out/r-app-$v-1.x86_64.rpm dist/out/r-app.x86_64.rpm
        cp dist/out/r-app_$v-1_amd64.deb dist/out/r-app_amd64.deb
        cp dist/out/r-app-$v-1-x86_64.pkg.tar.zst dist/out/r-app-x86_64.pkg.tar.zst
        cp dist/out/$t.tar.gz dist/out/r-app-x86_64-linux.tar.gz
    fi
    ls -l dist/out

# The Windows zip into dist/out. The MSI is made from this zip on Windows
# (scripts\build-msi.ps1, WiX v5): its setup wizard needs dialogs, which
# wixl cannot make.
#
# Build the Windows zip into dist/out (the MSI: scripts\build-msi.ps1 on Windows).
dist-windows:
    #!/usr/bin/env bash
    set -euo pipefail
    v=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
    nix build .#r-app-windows -o result-windows
    nix build .#r-app-ui -o result-ui
    rm -rf dist/stage/windows && mkdir -p dist/stage/windows dist/out
    install -m644 result-windows/bin/r-backend.exe dist/stage/windows/r-backend.exe
    cp -rL result-ui dist/stage/windows/web && chmod -R u+w dist/stage/windows/web
    # The zip, for running without installing: unzip anywhere, start
    # r-backend.exe (docs/install.md). Also the MSI's input.
    z=$PWD/dist/out/r-$v-windows-x64.zip; rm -f "$z"
    (cd dist/stage/windows && zip -qr "$z" r-backend.exe web) && zip -qj "$z" docs/install.md dist/windows/R.url
    # The same under a name without a version, for the README's link
    # (github.com/…/releases/latest/download/<name> needs a name that is
    # the same in every release). build-msi.ps1 does the same for the MSI.
    cp "$z" dist/out/r-windows-x64.zip
    ls -l dist/out/r-*
    echo "next, on Windows: scripts\\build-msi.ps1 (reads $z)"

# Install tests in containers with systemd and a real user manager (Debian,
# Ubuntu, Fedora, openSUSE, Arch, the tarball). Rootless podman; images
# shared with glpi-inv and ldap in ~/.cache/glpi-inv-containers. App on :3492.
#
# Test the Linux installers in containers: debian ubuntu fedora opensuse arch tarball, or all.
test-install distro="all": dist-linux
    scripts/test-install.sh {{distro}}

# The zip and the MSI (install, upgrade to patch+1, uninstall) under Wine.
# Wine is not Windows. App on :3494. The two MSIs come from Windows, built
# from this zip: scripts\build-msi.ps1, and with -Version <patch+1>.
#
# Test the Windows installers under Wine.
test-windows:
    #!/usr/bin/env bash
    set -euo pipefail
    v=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
    up=${v%.*}.$(( ${v##*.} + 1 ))
    just dist-windows
    for m in r-$v-x64.msi r-$up-x64.msi; do
        [ dist/out/$m -nt dist/out/r-$v-windows-x64.zip ] || {
            echo "dist/out/$m missing or older than the zip: on Windows run scripts\\build-msi.ps1 and scripts\\build-msi.ps1 -Version $up, copy both here" >&2
            exit 1
        }
    done
    R_UPGRADE_VERSION=$up nix shell --inputs-from . nixpkgs#wineWow64Packages.stable nixpkgs#unzip nixpkgs#curl \
        --command scripts/test-windows.sh

# Every installer, with SHA256SUMS, into dist/out - but the MSI, which
# scripts\build-msi.ps1 adds on Windows (to SHA256SUMS too).
dist: dist-linux dist-windows
    cd dist/out && rm -f SHA256SUMS && sha256sum * > SHA256SUMS && cat SHA256SUMS


# The Rstudio page's "Install R" / "Install RStudio" for real, one
# container per distribution (backend as root, installs through the API).
# Downloads several hundred MB per distribution.
#
# Test installing R and RStudio from the app: debian ubuntu fedora rocky opensuse arch, or all.
test-r-install distro="all": build
    scripts/test-r-install.sh {{distro}}

clean:
    cargo clean
    rm -rf frontend/fro/dist
