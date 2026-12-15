# Rust Desktop Starter

A small launcher for LAN desktop products: one host PC owns the database,
other PCs are thin clients over HTTP. Networking is solved once in a shared
crate; each product is mostly business logic, database, and screens.

Version `0.4.0` ships a **notes** example end-to-end (create, search, edit,
delete) so every shared pattern is exercised. Clone this repo, strip the
notes modules (checklist below), and build your product.

## Use (no flags, no terminal)

Double-click the app. On first launch a picker asks how this computer will
be used — the answer is remembered, and every later launch opens straight
into the app:

- **Host computer** — keeps the data, shares it with other computers.
  Pair others from **Network → Allow a new computer** (6-digit code,
  valid 2 minutes). Clients reconnect automatically after pairing once.
- **Just me (standalone)** — everything stays on this computer: no server,
  no discovery, no firewall prompt.
- **Connect to a host** — find the host on the LAN (or type its address),
  enter the code shown on the host once, done.

Roles can be changed later in **Network** (“Share with other computers”,
“Disconnect”, “Choose a different setup…”). Discovery is mDNS with a
manual-IP fallback; discovery is not authorization — pairing is required.
The host stores only token hashes and can revoke a device instantly.
Token storage: OS keyring when available, restricted file fallback otherwise.

- **Settings** (sidebar): appearance (Light/Dark/Contrast) and display zoom,
  remembered between launches. **Your data** exports all notes to a JSON file,
  imports notes from `exports/notes-import.json` in the data folder (imported
  notes are created fresh), and — on the host computer — writes a consistent
  snapshot of the database to `backups/` in the data folder.

- **Host/client, no sync engine (v1).** The host's SQLite database
  (WAL + busy timeout) is the single source of truth. Clients send
  requests; if the host is unreachable the app shows *Disconnected*
  instead of queueing writes. Never open the host DB over a file share.
  The host window warns before closing or leaving Host role while
  sharing, and shows a persistent “Sharing at \<LAN-IP\>:8787” banner.
  Discovery is continuous (hosts appear/leave live, keyed by host
  identity — a changed IP is picked up automatically), notes refresh
  in the background with backoff, and a saved client reconnects by
  itself when its host comes back.
- Plain HTTP on a **private** LAN is the v1 trade-off; TLS is a later step.

## Architecture

```
Host PC                              Client PCs
┌─────────────────────────┐          ┌─────────────────────────┐
│ app-egui (host role)    │          │ app-egui (client role)  │
│  ├─ product screens     │  HTTP    │  ├─ same screens        │
│  ├─ Axum API (app-core) │◄────────►│  └─ lan-net client      │
│  ├─ SQLite (authoritative)         └─────────────────────────┘
│  └─ lan-net server + mDNS advertise
└─────────────────────────┘
Standalone role: app-egui + app-core only, no server at all.
```

- **Stack:** Rust, `tokio` + `axum` + `reqwest` (rustls), `rusqlite`
  (bundled SQLite), `serde`, `uuid`, `tracing`, and `egui`/`eframe`
  for one small native binary on Windows/Linux. No broker, no custom
  TCP protocol. On Windows the UI renders with **wgpu (D3D12)** — Windows
  ships a WARP software adapter, so it opens even with no vendor graphics
  driver (where Glow fails: Microsoft's basic driver is OpenGL 1.1 only).
  Linux renders with Glow (Mesa llvmpipe covers VMs). This matches the
  proven stride product configuration. The exe is a GUI-subsystem
  binary — no cmd window on double-click; launched from a terminal it
  re-attaches to that console so diagnostics still print.
- **Windows builds statically link the MSVC CRT** (`.cargo/config.toml`), so
  the exe needs no Visual C++ Redistributable — CI audits this with `dumpbin`.
- **Windows startup failures** go to `%LOCALAPPDATA%\notes-starter\app.log`
  (plus `panic.log`) and a native error dialog — never a silent
  flash-and-close. `notes-starter --check` runs support diagnostics
  (data-dir writable, host port bind, saved-host reachability).
- **Firewall:** if Windows asks to allow the app, choose **Private**
  networks only. On Windows, the picker and Network screens include a
  “Windows network” check: it detects a Public-classified network
  and/or missing firewall rules and offers a one-click fix (one UAC
  prompt; falls back to showing the exact `netsh` commands). Linux
  gets the same treatment in the picker/Network screens: a plain-
  language firewall check with a one-click fix via the system
  password prompt (`pkexec` + `firewall-cmd`/`ufw`, scoped to this
  app's ports only) and copyable commands if the prompt is declined.
  Apart from that, check both PCs are on the same LAN; the host's
  Network screen shows this computer's `IP:8787` address for manual
  pairing.

## Crates

| Crate | Role |
|---|---|
| `crates/lan-net` | Shared and reusable: discovery, server/client bootstrap, pairing, device tokens, connection state. No product code. Optional egui widgets behind the `egui-ui` feature. |
| `crates/app-core` | This product: `domain/`, `db/` (schema + repositories), `services/`, `api/`. Replace the `notes` modules for a real product. |
| `crates/app-egui` | Desktop binary `notes-starter`: picker, host/client/standalone in one executable. Screens under `src/screens/`; settings/startup/logging in `src/settings.rs`, `src/startup.rs`, `src/logging.rs`. |
| `crates/shared-ui` | Shared visual system, presentation only: design tokens (`Rgb`/`Palette`, WCAG-derived accent ink), theme + Inter/JetBrains fonts, widget primitives, Lucide icon vocabulary, and shell regions (rail/sidebar/status/workspace), behind the `widgets`/`icons`/`shell` cargo features. No entry-point ownership — the app keeps window/renderer/startup. Product palette values live in `app-egui/src/theme.rs`. Run the showcase with `cargo run -- --showcase`. |

Product identity (app id, mDNS service name, port, db filename) lives in one
place: `crates/app-core/src/config.rs`. The picker, pairing, discovery,
logging, and Windows behaviour come free in every clone — your work is the
marked example modules only.

## Run (developers)

```sh
cargo run            # plain: first-run picker, or the saved role after that
cargo run -- --check # support diagnostics, no window needed
```

Developer overrides (never needed by end users): `--mode host|client|standalone`,
`--data-dir PATH`, `--port N`, `--name LABEL`, `--host URL`,
`--serve-only` (host server without a window, for terminal debugging/CI),
and `--renderer glow|wgpu` (Windows support override). To test
host + client on one machine:

```sh
cargo run                                  # terminal 1: pick Host, note the code
cargo run -- --mode client --data-dir ./client-data   # terminal 2: pair with the code
```

Data (database, settings, tokens, logs) lives in the platform data dir
(`notes-starter`) unless `--data-dir` is given. Windows packaging note:
the app must be allowed through Windows Firewall on a *Private* network;
a proper installer that adds the rule is planned after the portable
release (below). Unsigned builds may trigger SmartScreen
(“More info” → “Run anyway”).

## Distribution

Pushing a semver tag (`0.2.0`, `0.3.0`, …) on `main` runs
`.github/workflows/release.yml`: it builds Linux (ubuntu-22.04) and
Windows (MSVC) release binaries, audits Windows DLL dependencies, and
attaches archives **and a Windows installer** (plus `SHA256SUMS.txt`) to
a GitHub Release.

- **Windows (recommended):** `notes-starter-<version>-windows-setup.exe`
  (Inno Setup 6). Per-user install — no admin rights — with Start menu
  shortcuts, an optional desktop shortcut (checked by default), a branded
  uninstaller, and a branded EXE/shortcut icon. Build it locally with
  `pwsh scripts/build-windows-installer.ps1 -Version 0.4.0` (needs
  `choco install innosetup -y`). The plain `.zip` remains as a portable
  fallback. Unsigned builds still show SmartScreen on first run.
- **Linux:** `.tar.gz` with the binary, a `.desktop` file that uses the
  bundled `notes-starter` icon, and hicolor PNGs for 48px/256px.

CI (`ci.yml`) runs fmt/clippy/tests on Linux + Windows for every push/PR,
including a Windows launch-and-health smoke test.

## Verify

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
cargo test -p lan-net --test discovery -- --ignored --nocapture   # live mDNS check
```

`crates/lan-net/tests/echo_route.rs` is the reuse proof: a new "product" is
a state type plus one protected route. `crates/app-core/tests/host_client.rs`
exercises pairing, idempotent create, search, update, delete over real HTTP.

## Strip the example, keep the platform

1. Delete/replace the notes modules:
   `app-core/src/domain/notes.rs`, `db/notes_repo.rs`,
   `db/migrations/0001_notes.sql`, `services/notes_service.rs`,
   `api/notes.rs`, `app-egui/src/screens/notes_screen.rs`,
   `screens/note_editor.rs`, and their tests.
2. Add your domain next to them — same shapes:
   `domain/<thing>.rs` → `db/<thing>_repo.rs` + migration →
   `services/<thing>_service.rs` → `api/<thing>.rs` → `screens/<thing>_screen.rs`.
3. Wire the new routes/service in `app-core/src/api/mod.rs` and the adapter
   in `app-egui/src/adapter.rs`.
4. Change the example identity in `app-core/src/config.rs`
   (`app_id`, service type such as `_school._tcp`, port, db filename,
   display name) and the binary name in `crates/app-egui/Cargo.toml`.
5. Keep `lan-net` and the picker/settings/logging shell untouched. When a
   second product repeats a pattern inside `app-core` (e.g. a SQLite
   helper), extract it then — not before.

## Workflow

See `AGENTS.md`: feature branches merge into `main`, plain semver tags
(`0.1.0`, `0.2.0`, …) only on tested release merges, only `main` is pushed.
