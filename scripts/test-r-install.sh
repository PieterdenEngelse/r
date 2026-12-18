#!/usr/bin/env bash
# The Rstudio page's "Install R" / "Install RStudio", for real, in a
# container per distribution: the backend runs there as root (so no
# pkexec), the test presses install through the API, waits for the job,
# and checks that the backend then finds the programs.
#
#   scripts/test-r-install.sh [debian|ubuntu|fedora|rocky|opensuse|arch|all]
#
# The backend binary is target/debug/r-backend, run straight from this
# box's Nix store (mounted read-only), so no release build is needed: its
# install scripts use the container's own sh, apt, dnf, zypper or pacman.
# Each distribution downloads R, and RStudio where the app installs it:
# several hundred MB per run. Rootless podman, --network=host, port 3493.
# Storage and base images are shared with glpi-inv and ldap's tests.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
bin=$repo/target/debug/r-backend
port=3493
api=http://127.0.0.1:$port/api

cfg=$repo/dist/test
export CONTAINERS_REGISTRIES_CONF=$cfg/registries.conf
storage_conf=$(mktemp)
cat >"$storage_conf" <<CONF
[storage]
driver = "overlay"
graphroot = "$HOME/.cache/glpi-inv-containers/storage"
runroot = "${XDG_RUNTIME_DIR:-/tmp}/glpi-inv-containers"
CONF
export CONTAINERS_STORAGE_CONF=$storage_conf
policy=(--signature-policy "$cfg/policy.json")

declare -A IMAGE=(
    [debian]=docker.io/library/debian:13
    [ubuntu]=docker.io/library/ubuntu:26.04
    [fedora]=docker.io/library/fedora:45
    [rocky]=docker.io/library/rockylinux:9
    [opensuse]=docker.io/opensuse/leap:16.0
    [arch]=docker.io/library/archlinux:latest
)
# What the app installs there: rstudio (which brings R) or only r.
declare -A WHAT=(
    [debian]=rstudio [ubuntu]=rstudio [fedora]=rstudio [rocky]=rstudio
    [opensuse]=r [arch]=r
)

pass() { printf '  \033[32mPASS\033[0m %s\n' "$*"; }
fail() { printf '  \033[31mFAIL\033[0m %s\n' "$*"; exit 1; }

c=""
cleanup() {
    local rc=$?
    [ -n "$c" ] && podman rm -f "$c" >/dev/null 2>&1 || true
    rm -f "$storage_conf"
    exit "$rc"
}
trap cleanup EXIT

field() { python3 -c "import json,sys; d=json.load(sys.stdin); print(eval(sys.argv[1]))" "$1"; }

run() {
    local d=$1 what=${WHAT[$1]}
    echo "== $d (${IMAGE[$d]}): install $what"
    c=r-install-test-$d
    podman rm -f "$c" >/dev/null 2>&1 || true
    podman pull "${policy[@]}" -q "${IMAGE[$d]}" >/dev/null
    podman run -d --name "$c" --network=host \
        -v /nix/store:/nix/store:ro -v "$bin:/r-backend:ro" \
        -e R_APP_LISTEN=127.0.0.1:$port -e RUST_LOG=info \
        "${IMAGE[$d]}" /r-backend >/dev/null
    for _ in $(seq 30); do curl -sf "$api/health" >/dev/null && break; sleep 1; done
    curl -sf "$api/health" >/dev/null || { podman logs "$c" | tail; fail "backend up"; }
    os=$(curl -sf "$api/install" | field 'd["os"]')
    [ "$os" != other ] && pass "detected as $os" || fail "detected ($os)"
    curl -sf -X POST -H 'Content-Type: application/json' -d '{}' "$api/install/$what" >/dev/null \
        && pass "install started" || fail "install started"
    local state=running
    for _ in $(seq 360); do  # up to 30 minutes
        sleep 5
        state=$(curl -sf "$api/install" | field 'd["job"]["state"]')
        [ "$state" = running ] || break
    done
    if [ "$state" != done ]; then
        curl -sf "$api/install" | field '"\n".join(d["job"]["log"][-25:])'
        fail "job ended $state"
    fi
    pass "job done"
    s=$(curl -sf "$api/install")
    [ "$(echo "$s" | field 'd["programs"][0]["installed"]')" = True ] \
        && pass "R found: $(echo "$s" | field 'd["programs"][0]["path"]')" || fail "R found"
    podman exec "$c" sh -c 'R --version | head -1'
    if [ "$what" = rstudio ]; then
        [ "$(echo "$s" | field 'd["programs"][1]["installed"]')" = True ] \
            && pass "RStudio found: $(echo "$s" | field 'd["programs"][1]["path"]')" || fail "RStudio found"
    else
        [ "$(echo "$s" | field 'd["programs"][1]["plan"]["kind"]')" = manual ] \
            && pass "RStudio offered as a link" || fail "RStudio plan"
    fi
    podman rm -f "$c" >/dev/null; c=""
}

target=${1:-all}
if [ "$target" = all ]; then
    for d in debian ubuntu fedora rocky opensuse arch; do run "$d"; done
else
    [ -n "${IMAGE[$target]:-}" ] || { echo "unknown: $target" >&2; exit 2; }
    run "$target"
fi
