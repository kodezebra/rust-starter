# Rust Desktop Starter

A small launcher for LAN desktop products: one host PC owns the database,
other PCs are thin clients over HTTP. Networking is solved once in a shared
crate; each product is mostly business logic, database, and screens.

Version `0.1.0` ships a **notes** example end-to-end (create, search, edit,
delete) so every shared pattern is exercised. Clone this repo, strip the
notes modules (checklist below), and build your product.

## Architecture

```
Host PC                              Client PCs
┌─────────────────────────┐          ┌─────────────────────────┐
│ app-egui (host mode)    │          │ app-egui (client mode)  │
│  ├─ notes screens       │  HTTP    │  ├─ same notes screens  │
│  ├─ Axum API (app-core) │◄────────►│  └─ lan-net client      │
│  ├─ SQLite (authoritative)         └─────────────────────────┘
│  └─ lan-net server + mDNS advertise
└─────────────────────────┘
```

- **Host/client, no sync engine (v1).** The host's SQLite database is the
  single source of truth. Clients send requests; if the host is unreachable
  the client shows *Disconnected* instead of queueing writes.
- **Discovery:** mDNS (`mdns-sd`) advertisement/browse, with manual-IP
  fallback. Discovery is not authorization — pairing is required.
- **Pairing:** host shows a 6-digit code (2 minutes, 3 attempts); client
  exchanges it once for a per-device token. Token storage: OS keyring when
  available (`keyring` feature), restricted file fallback otherwise.
  The host stores only token hashes and can revoke a device instantly.
- **Stack:** Rust, `tokio` + `axum` + `reqwest`, `rusqlite` (bundled SQLite,
  WAL), `serde`, `uuid`, `tracing`, and `egui`/`eframe` for one small native
  binary on Windows/Linux. No broker, no custom TCP protocol.

Plain HTTP on a **private** LAN is the v1 trade-off; TLS is a later step.
Never expose the host SQLite file over a network share — clients use HTTP only.

## Crates

| Crate | Role |
|---|---|
| `crates/lan-net` | Shared and reusable: discovery, server/client bootstrap, pairing, device tokens, connection state. No product code. Optional egui widgets behind the `egui-ui` feature. |
| `crates/app-core` | This product: `domain/`, `db/` (schema + repositories), `services/`, `api/`. Replace the `notes` modules for a real product. |
| `crates/app-egui` | Desktop binary `notes-starter`: host and client in one executable. Screens under `src/screens/`. |

Product identity (app id, mDNS service name, port, db filename) lives in one
place: `crates/app-core/src/config.rs`.

## Run

Two computers on the same private LAN (or one machine, two data dirs):

```sh
# Host PC (first the host only):
cargo run -p app-egui -- --mode host

# Second PC / second instance:
cargo run -p app-egui -- --mode client --data-dir ./client-data
```

1. On the host: **Network → Allow a new computer** — note the 6-digit code.
2. On the client: **Network → Look for computers…** (or type the host's IP),
   enter the code, **Connect**. Pairing happens once; reconnect is automatic.

Useful flags: `--port N`, `--name LABEL`, `--host 192.168.1.10` (client),
`--help`. Data (database, tokens) lives in the platform data dir
(`notes-starter`) unless `--data-dir` is given.

Windows notes: the app must be allowed through Windows Firewall on a
*Private* network profile. Installer/firewall automation is intentionally
not in `0.1.0` — expect that headache to be handled as a follow-up.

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
5. Keep `lan-net` untouched. When a second product repeats a pattern inside
   `app-core` (e.g. a SQLite helper), extract it then — not before.

## Workflow

See `AGENTS.md`: feature branches merge into `main`, plain semver tags
(`0.1.0`, `0.2.0`, …) on `main`, only `main` is pushed.
