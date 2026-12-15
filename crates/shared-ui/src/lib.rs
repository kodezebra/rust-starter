//! Shared look-and-feel for egui desktop apps.
//!
//! Presentation only: plain-data tokens, theme installation, (behind the
//! `widgets`/`icons`/`shell` features) widget primitives, the icon vocabulary,
//! and shell regions. No I/O, no domain vocabulary, no entry-point ownership —
//! the host app decides window, renderer, and startup flow.
//!
//! Split trigger (one crate today, Stride's `ui-kit`/`ui-shell` tomorrow):
//! a second product with genuinely different chrome, or a non-egui consumer
//! of the tokens. Until then the module boundaries below are the contract.

pub mod palette;
pub mod text;
pub mod tokens;

#[cfg(feature = "widgets")]
pub mod components;
#[cfg(feature = "widgets")]
pub mod theme;

#[cfg(feature = "icons")]
pub mod icons;

#[cfg(feature = "shell")]
pub mod shell;
#[cfg(feature = "shell")]
pub mod showcase;
