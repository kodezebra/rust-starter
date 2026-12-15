//! Windows executable icon: without an embedded `RT_GROUP_ICON`, Explorer,
//! the Start menu, and pinned taskbar buttons show the generic glyph —
//! the “icons don't show” bug. The runtime window icon (titlebar/alt-tab)
//! is set separately in `main.rs` from the bundled PNG.

#[cfg(windows)]
fn main() {
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/notes-starter.ico");
    resource
        .compile()
        .expect("failed to embed the Windows executable icon");
}

#[cfg(not(windows))]
fn main() {}
