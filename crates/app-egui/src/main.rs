#![cfg_attr(windows, windows_subsystem = "windows")]

mod adapter;
mod app;
mod args;
mod background;
mod backup;
mod components;
mod diagnostics;
mod error_dialog;
mod firewall_fix;
mod logging;
mod screens;
mod settings;
mod startup;
mod theme;

use args::RendererChoice;
use lan_net::discovery;
use settings::{initial_role, Role, Settings};
use std::path::{Path, PathBuf};

fn main() {
    // GUI-subsystem binary: double-clicking must not open a cmd
    // window. When launched from a terminal, re-attach to its
    // console so --help/--check/--serve-only output still works.
    #[cfg(windows)]
    unsafe {
        let _ = windows_sys::Win32::System::Console::AttachConsole(u32::MAX);
    }
    std::process::exit(real_main());
}

fn real_main() -> i32 {
    let args = match args::parse() {
        Ok(args) => args,
        Err(error) => {
            error_dialog::report(&error, &data_dir_hint());
            return 1;
        }
    };
    let data_dir = args
        .data_dir
        .clone()
        .unwrap_or_else(app_core::config::default_data_dir);
    match run(&args, &data_dir) {
        Ok(code) => code,
        Err(error) => {
            error_dialog::report(&error, &data_dir);
            1
        }
    }
}

fn run(args: &args::Args, data_dir: &Path) -> anyhow::Result<i32> {
    let _logging_guard = logging::init(data_dir);

    #[cfg(not(windows))]
    if args.renderer == Some(RendererChoice::Wgpu) {
        anyhow::bail!("--renderer wgpu is only available in Windows builds");
    }

    let mut config = app_core::ProductConfig::notes_example();
    if let Some(port) = args.port {
        config.lan.port = port;
    }

    let settings = Settings::load(data_dir);
    let role = initial_role(args.mode, &settings);
    let label = args
        .name
        .clone()
        .or_else(|| {
            if settings.host_name.trim().is_empty() {
                None
            } else {
                Some(settings.host_name.clone())
            }
        })
        .unwrap_or_else(discovery::local_host_name);
    // CLI-forced roles (tests, second instance) never overwrite the
    // saved picker choice.
    let persist_settings = args.mode.is_none();

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    if args.check {
        let client_base = args
            .host_url
            .clone()
            .or_else(|| settings.last_base_url.clone());
        let ok = diagnostics::run_check(&rt, &config, data_dir, role, client_base);
        return Ok(if ok { 0 } else { 1 });
    }

    if args.serve_only {
        if role != Some(Role::Host) {
            anyhow::bail!("--serve-only needs the host role (--mode host or a saved host role)");
        }
        diagnostics::serve_only(&rt, &config, data_dir, &label)?;
        return Ok(0);
    }

    let initial_url = args
        .host_url
        .clone()
        .or_else(|| settings.last_base_url.clone())
        .unwrap_or_default();
    let zoom = settings.zoom();
    let theme = settings.theme();
    let mut app = app::NotesApp::new(
        rt,
        config.clone(),
        data_dir.to_path_buf(),
        settings,
        persist_settings,
        role,
        initial_url,
        label,
    )?;
    app.showcase = args.showcase;

    let (inner, min) = if args.showcase {
        ([1180.0, 760.0], [880.0, 560.0])
    } else {
        ([880.0, 620.0], [640.0, 440.0])
    };
    // Runtime window icon (titlebar/alt-tab) from the bundled PNG — the
    // Stride-proven path. The EXE resource icon (Explorer/shortcuts/pinned)
    // is embedded separately by build.rs on Windows.
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size(inner)
        .with_min_inner_size(min);
    let viewport =
        match eframe::icon_data::from_png_bytes(include_bytes!("../assets/notes-starter.png")) {
            Ok(icon) => viewport.with_icon(icon),
            Err(e) => {
                tracing::warn!("bundled app icon failed to load: {e}");
                viewport
            }
        };
    let options = eframe::NativeOptions {
        renderer: renderer_for(args),
        viewport,
        ..Default::default()
    };
    // Renderer setup panics in backend internals must surface as a
    // dialog + log entry, never as a bare exit-101 flash-close.
    let native_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        eframe::run_native(
            &config.lan.display_name,
            options,
            Box::new(
                move |creation| -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
                    theme::apply(&creation.egui_ctx, zoom, theme);
                    Ok(Box::new(app))
                },
            ),
        )
    }));
    match native_result {
        Ok(Ok(())) => Ok(0),
        Ok(Err(e)) => Err(anyhow::anyhow!("{e}")),
        Err(payload) => Err(anyhow::anyhow!(
            "renderer failed during window startup: {}",
            panic_message(&payload)
        )),
    }
}

fn panic_message(payload: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "unknown panic".to_string()
    }
}

/// Windows defaults to wgpu: D3D12 works with no vendor driver at all
/// (WARP software adapter), where Glow fails on Microsoft's OpenGL 1.1
/// basic driver. Linux defaults to Glow (Mesa llvmpipe covers VMs and
/// needs no Vulkan loader). `--renderer` overrides for support.
fn renderer_for(args: &args::Args) -> eframe::Renderer {
    #[cfg(windows)]
    {
        match args.renderer {
            Some(RendererChoice::Glow) => eframe::Renderer::Glow,
            _ => eframe::Renderer::Wgpu,
        }
    }
    #[cfg(not(windows))]
    {
        let _ = args;
        eframe::Renderer::default()
    }
}

fn data_dir_hint() -> PathBuf {
    let mut iter = std::env::args();
    while let Some(arg) = iter.next() {
        if arg == "--data-dir" {
            if let Some(value) = iter.next() {
                return PathBuf::from(value);
            }
        }
    }
    app_core::config::default_data_dir()
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_png_is_a_valid_window_icon() {
        let png: &[u8] = include_bytes!("../assets/notes-starter.png");
        assert!(eframe::icon_data::from_png_bytes(png).is_ok());
    }
}
