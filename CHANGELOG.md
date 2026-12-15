# Changelog

All notable changes to this starter are documented here. Versions are plain
semver tags on `main` (`AGENTS.md`); in `0.x`, patch = fixes, minor = features.

## 0.4.0

### Added

- `crates/shared-ui`: reusable visual system (tokens, AA-checked palettes,
  Inter/JetBrains fonts, Lucide icons, widget primitives, shell regions) and
  a live showcase (`cargo run -- --showcase`).
- POS/Clinic button tiers and inputs: primary/secondary/quiet/danger/
  destructive + compact heights, measured widths, scoped focus rings, footer
  helper; text/secret/multiline/unit/prefixed fields and inline errors.
- Settings screen: Light/Dark/Contrast palettes and display zoom ladder,
  persisted between launches.
- Data safety: notes JSON export/import and a consistent SQLite backup
  (`VACUUM INTO`) on the host/standalone computer.
- Windows installer (Inno Setup 6): per-user install without admin rights,
  Start menu + optional desktop shortcut (checked), branded uninstaller,
  branded EXE/shortcut icon. Portable ZIP remains as a fallback.
- Generated app icon (PNG/ICO), embedded in the EXE as a Windows resource and
  used as the runtime window icon; Linux hicolor icons for the `.desktop` file.
- CI validates the Inno Setup script on every Windows PR; release builds
  attach the installer, both archives, and checksums.

### Changed

- Real screens now use the shared shell/components instead of bare egui
  widgets; the design-token guard covers all screens.
- Product identity/version text updated throughout.

### Notes

- Still a starter: no offline write queue, TLS, accounts/RBAC, printing, or
  code signing. Unsigned installer shows SmartScreen on first run.
