# Agent Instructions

## Package Manager
- Cargo workspace (Rust): `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`

## File-Scoped Commands
| Task | Command |
|---|---|
| Test one crate | `cargo test -p lan-net` / `-p app-core` / `-p app-egui` |
| Lint one crate | `cargo clippy -p <crate> --all-targets -- -D warnings` |
| Run app (first-run picker if unset) | `cargo run` |
| Second instance for testing | `cargo run -- --mode client --data-dir ./client-data` |
| Diagnostics | `cargo run -- --check` |

## Layout
- `crates/lan-net` — shared, reusable LAN layer (discovery, server/client, pairing, tokens). No product domain, no egui screens, no product schema.
- `crates/app-core` — this product only: `domain/`, `db/`, `services/`, `api/`. Example code lives in `notes` modules; replace for a real product.
- `crates/app-egui` — binary UI only. Screens in `src/screens/`, shared widgets in `src/components/`. Role picker/settings/startup/logging live in `src/screens/role_picker.rs`, `src/settings.rs`, `src/startup.rs`, `src/logging.rs` — end users never pass CLI flags; `--mode/--port/--data-dir` are developer overrides only.
- Product config (app id, service name, port, db name) lives in one place: `crates/app-core/src/config.rs`.
- Keep files ≤ ~300 lines, one responsibility each; `lib.rs`/`main.rs` are wiring only.

## Commit Attribution
- No AI contributors: commit only as the repository's configured user; no `Co-authored-by` or other AI-attribution trailers; never change the author to an AI identity.

## Git Workflow
- Never commit directly on `main`: create a feature branch, work there, merge into `main` (`--no-ff`) when verified.
- Version tags are plain semver on `main`: `0.1.0`, `0.2.0`, … Tag only tested release merges, not every merge. In `0.x`: patch = fixes, minor = features (starter APIs may shift). `1.0.0` only when Windows installer support is real, a cloned product is in real use, and the `lan-net` API is committed stable. Release tags are separate from the wire protocol (`/api/v1`).
- No branch upstreams: never push a feature branch or set one tracking a remote. If a remote is configured, push `main` (and its release tag) only.

## Conventions
- Host owns the sole SQLite database (WAL + busy timeout); clients use HTTP only — never open the host DB over a file share.
- Discovery is not authorization: devices must pair (host-shown code) before API access.
- Never log tokens, pairing codes, or Authorization headers.
- Prefer proven crates over hand-rolled equivalents; add a dependency only when the stdlib/proven crate can't do it.
- Windows renders with wgpu (D3D12/WARP — works with no vendor driver), Linux with Glow; eframe/egui stay pinned to the stride-proven 0.36.2 feature set. Startup failures must land in `app.log` + a dialog, never console-only. Never disable the firewall or self-elevate; installer may add Private-profile rules only. Linux firewall fixes likewise go through `pkexec` (`firewall-cmd`/`ufw`), scoped to this app's ports only.
