#!/bin/sh
# Install r-app for the user running this, no root needed - any Linux
# with systemd, NixOS included (the binary is static).
#
#   ./install.sh               install or upgrade, start r.service
#   ./install.sh --uninstall   stop and remove it (settings and logs stay)
#
# Puts the program in ~/.local/lib/r and the unit in
# ~/.config/systemd/user - the same places as the repo's `just deploy`.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
lib=$HOME/.local/lib/r
units=${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user
unit=$units/r.service

if [ "$(id -u)" = 0 ]; then
    echo "Run this as the user who will use the app, not as root." >&2
    echo "For every user on the machine, install the .deb / .rpm / Arch package instead." >&2
    exit 1
fi

have_user_systemd() {
    command -v systemctl >/dev/null 2>&1 && systemctl --user show-environment >/dev/null 2>&1
}

if [ "${1:-}" = "--uninstall" ]; then
    if have_user_systemd; then
        systemctl --user disable --now r.service 2>/dev/null || true
    fi
    rm -f "$unit"
    have_user_systemd && systemctl --user daemon-reload || true
    rm -rf "$lib"
    echo "Removed. Kept your settings (${XDG_CONFIG_HOME:-$HOME/.config}/r/env) and logs (~/.local/state/r)."
    exit 0
fi

mkdir -p "$lib"
# The bundle by rotation, so a running backend never serves a half-copied
# page; the binary renamed into place (writing over a running one fails).
rm -rf "$lib/web.new" "$lib/web.old"
cp -r "$here/web" "$lib/web.new"
if [ -d "$lib/web" ]; then mv "$lib/web" "$lib/web.old"; fi
mv "$lib/web.new" "$lib/web"
rm -rf "$lib/web.old"
cp "$here/r-backend" "$lib/.backend.new"
chmod 755 "$lib/.backend.new"
mv -f "$lib/.backend.new" "$lib/r-backend"

"$lib/r-backend" init-config

if have_user_systemd; then
    mkdir -p "$units"
    cp "$here/r.user.service" "$unit"
    chmod 644 "$unit"
    systemctl --user daemon-reload
    systemctl --user enable r.service
    systemctl --user restart r.service
    echo "r.service is running: open http://127.0.0.1:3400"
else
    echo "No systemd user session here, so nothing starts it at login."
    echo "Start it by hand: $lib/r-backend"
fi
