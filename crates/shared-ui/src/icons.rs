//! The icon vocabulary, behind the `icons` feature.
//!
//! Apps name a glyph through [`Icon`] and never through the icon crate, so
//! replacing the set is a change in this file alone. Constants are named
//! after the drawing, not the business meaning (`shared-ui` has no domain).
//! Adding an icon means adding a constant here — that is the point.

/// One glyph, drawn as a stroked SVG at the caller's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Icon(egui_lucide::Lucide);

impl Icon {
    /// Stroke width in the 24-unit viewBox (Lucide default 2.0; 1.75 reads
    /// better at 18–22px chrome sizes).
    pub const STROKE: f32 = 1.75;

    /// Look up by Lucide kebab-case name (e.g. from a settings file). Unknown
    /// names return `None`, never panic.
    pub fn named(name: &str) -> Option<Self> {
        egui_lucide::Lucide::from_name(name).map(Self)
    }

    pub fn name(self) -> &'static str {
        self.0.name()
    }

    /// Draw in the current text colour.
    pub fn paint(self, ui: &mut egui::Ui, size: f32) -> egui::Response {
        ui.add(
            egui_lucide::LucideIcon::new(self.0)
                .size(size)
                .stroke_width(Self::STROKE),
        )
    }

    /// Draw in an explicit colour (state-carrying glyphs).
    pub fn paint_colored(
        self,
        ui: &mut egui::Ui,
        size: f32,
        color: egui::Color32,
    ) -> egui::Response {
        ui.add(
            egui_lucide::LucideIcon::new(self.0)
                .size(size)
                .stroke_width(Self::STROKE)
                .color(color),
        )
    }

    /// The icon as an image, for callers that place it themselves.
    pub fn image(self, size: f32, color: egui::Color32) -> egui::Image<'static> {
        egui_lucide::LucideIcon::new(self.0)
            .size(size)
            .stroke_width(Self::STROKE)
            .color(color)
            .image()
    }

    // Navigation
    pub const DASHBOARD: Self = Self(egui_lucide::Lucide::LayoutDashboard);
    pub const HOUSE: Self = Self(egui_lucide::Lucide::House);
    pub const FOLDER: Self = Self(egui_lucide::Lucide::Folder);
    pub const USERS: Self = Self(egui_lucide::Lucide::Users);
    pub const CHART: Self = Self(egui_lucide::Lucide::ChartColumn);
    pub const SETTINGS: Self = Self(egui_lucide::Lucide::Settings);
    pub const PACKAGE: Self = Self(egui_lucide::Lucide::Package);
    pub const RECEIPT: Self = Self(egui_lucide::Lucide::Receipt);
    pub const NETWORK: Self = Self(egui_lucide::Lucide::Network);
    pub const NOTE: Self = Self(egui_lucide::Lucide::NotebookPen);

    // Actions
    pub const SEARCH: Self = Self(egui_lucide::Lucide::Search);
    pub const PLUS: Self = Self(egui_lucide::Lucide::Plus);
    pub const MINUS: Self = Self(egui_lucide::Lucide::Minus);
    pub const CLOSE: Self = Self(egui_lucide::Lucide::X);
    pub const TRASH: Self = Self(egui_lucide::Lucide::Trash2);
    pub const CHECK: Self = Self(egui_lucide::Lucide::Check);
    pub const BACK: Self = Self(egui_lucide::Lucide::ArrowLeft);
    pub const BELL: Self = Self(egui_lucide::Lucide::Bell);

    // Direction
    pub const CHEVRON_DOWN: Self = Self(egui_lucide::Lucide::ChevronDown);
    pub const CHEVRON_RIGHT: Self = Self(egui_lucide::Lucide::ChevronRight);
    pub const CHEVRON_LEFT: Self = Self(egui_lucide::Lucide::ChevronLeft);

    // Status / identity
    pub const WIFI: Self = Self(egui_lucide::Lucide::Wifi);
    pub const WIFI_OFF: Self = Self(egui_lucide::Lucide::WifiOff);
    pub const WARNING: Self = Self(egui_lucide::Lucide::TriangleAlert);
    pub const DONE: Self = Self(egui_lucide::Lucide::CircleCheck);
    pub const USER: Self = Self(egui_lucide::Lucide::User);
    pub const MONEY: Self = Self(egui_lucide::Lucide::Banknote);
    pub const PALETTE: Self = Self(egui_lucide::Lucide::Command);
    pub const SUN: Self = Self(egui_lucide::Lucide::Sun);
    pub const MOON: Self = Self(egui_lucide::Lucide::Moon);
    pub const CONTRAST: Self = Self(egui_lucide::Lucide::Contrast);
}
