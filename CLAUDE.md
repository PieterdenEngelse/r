# CLAUDE.md

Guidance for Claude Code working in this repository.

## What this is

**r** - a web app that teaches the R language to beginners. Pages such as
Datatypes and Rstudio present one topic each as tiles: a name and one
plain sentence, with optional (i) buttons for a little more.

Scaffolded from `~/Projects/ldap` - workspace with `backend/`,
`frontend/fro/`, `tools/r-cli/`, plus `systemd/`, `docs/`, and a `Justfile`
as the one definition of every command. Stack is the same: **axum**
backend, **Dioxus 0.7** web frontend, Tailwind + daisyUI.

## Build and run

**There is no system-wide Rust on this machine.** Everything goes through
the dev shell:

```sh
nix develop --command just --list
```

| recipe | what |
|---|---|
| `just build` | backend only |
| `just gate` | fmt check + tests |
| `just gate-rust` | the above plus clippy, frontend included |
| `just build-frontend` | wasm bundle via dx |
| `just dev-frontend` | dx dev server on :8299, hot reload (needs `just run`) |
| `just run` | the backend on 127.0.0.1:3400 |
| `just settings` | every setting with the value the backend would use |
| `just install-service` | one-time: `~/.config/r/env`, the user unit, enabled |
| `just deploy` | install to `~/.local/lib/r`; restarts `r.service` only if the backend binary changed |
| `just dist` | every installer into `dist/out/` (`dist-linux`: .deb .rpm Arch tarball; `dist-windows`: .zip; the .msi is built from it on Windows by `scripts\build-msi.ps1`) - see `docs/install.md` |
| `just test-install [distro]` | the Linux installers in containers with systemd (app on :3492) |
| `just test-windows` | the zip and MSI under Wine (app on :3494) |
| `just graphics-images` | redraw the Graphics examples' pictures from their .R files, with real R |
| `just test-r-install [distro]` | the Rstudio page's Install R / RStudio, for real, per distribution (:3493) |

`cargo build` at the root builds **only** the backend (`default-members`).
The frontend is a wasm target.

The flake sees only files git knows - `git add -N` a new source file.

## Seeing a change

| what changed | step on :8299 |
|---|---|
| text or markup inside `rsx!` | nothing: hot reload |
| other Rust (logic, a new component, a route) | `just build-frontend`, then Ctrl+Shift+R |
| the backend (`/api`, settings) | `just deploy`: :8299 proxies `/api` to :3400 |

## Rules

- **Every setting is registered in `backend/src/settings.rs`** and read
  through `settings::var`. A test fails on a stray `env::var("R_APP…")`;
  `r-backend print-env-template` is generated from the registry.
- **"Backend unreachable" and "empty result" stay distinct states** in the
  frontend.
- **Credentials come from the environment only** (`~/.config/r/env`,
  chmod 600). Never a file in the repo, never anything Nix copies.
- **The frontend's response types duplicate the backend's** deliberately
  (no shared crate). Every field `Option`, so drift degrades to a blank
  cell. Change the two together.
- **`dioxus` stays `=`-pinned to the dx in flake.nix**; bump both together.
  `dioxus-router` stays a caret range.
- **Font floor: 18px.** `assets/styling/index.css` maps text-xs, text-sm
  and text-base to 1.125rem and lifts daisyUI's fixed sizes to match, so
  nothing renders smaller. Headings use text-xl or bigger to stand out.
- **Every tile header has an info button**, on sub-pages too. The texts
  live in `frontend/fro/src/pages/tile_info.rs`, keyed by page (or
  datatype) and tile title; a new tile gets an entry there.
- **Write for R beginners.** Plain words, short sentences, no jargon
  (attributes, coercion, recycling, storage types, bit widths). No code
  examples on tiles or in info texts; naming a function such as `c()` or
  `str(x)` is fine. The exceptions: each Datatypes tile's "Examples in
  R code" link (`pages/examples.rs`) and the examples under its
  "Conversion" text (`pages/conversion.rs`) and the class() modal
  (`CLASS_EXAMPLES`, pde 2026-12-18), and the Functions page's
  "Formals and body" card and each Functions tile's "Examples in R code"
  (`pages/functions.rs`, pde 2026-12-18), and every Graphics tile's
  "Example in R code" (`pages/graphics_examples.rs`, pde 2026-12-19:
  code plus the picture R draws; the code is `assets/graphics/*.R`, the
  pictures are redrawn by `just graphics-images`), and the Dataset page's
  "Make a variable of the Dataset" page (`pages/dataset.rs`, pde
  2026-12-19, pde's own text), and each geom_ function's modal in the
  ggplot2 "geom_ layer" modal (`pages/geoms.rs`, pde 2026-12-19: code
  plus the picture R draws; the code is `assets/geoms/*.R`, the pictures
  are redrawn by `just geom-images`) - code plus
  what R prints, every output checked against real R (`nix shell nixpkgs#R`). Leave out rare things (complex, raw) rather than
  explain them. Tiles stay one short sentence; modals explain fully - what
  it is, why you would use it, how, and the usual beginner mistakes
  (pde, 2026-12-18: "explain everything, all modals, more extensive"). A
  modal body over 700 characters opens wider with two newspaper columns
  (`components/info.rs`), so it still fits unscrolled.

## Where the rest lives

Topic notes go in `docs/claude/`, one file per area, each self-contained.

| file in `docs/claude/` | read it before |
|---|---|
| `installers.md` | touching `dist/`, `nix/`, the flake's packages, `envfile.rs`, `install.rs`, the install panel, or anything that assumes systemd, a path, or this box |
