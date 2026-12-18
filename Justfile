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

clean:
    cargo clean
    rm -rf frontend/fro/dist
