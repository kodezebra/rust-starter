#![cfg_attr(windows, windows_subsystem = "windows")]

mod adapter;
mod app;
mod args;
mod components;
mod diagnostics;
mod error_dialog;
mod logging;
mod screens;
mod settings;
mod startup;
#[cfg(windows)]
mod supervisor;
mod theme;

use args::RendererChoice;
use lan_net::discovery;
use settings::{initial_role, RendererPref, Role, Settings};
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

    // Normal Windows launches go through the renderer supervisor,
    // which spawns this same binary as a --ui-child process.
    #[cfg(windows)]
    if args.ui_child.is_none() && args.renderer.is_none() && !args.check && !args.serve_only {
        return supervisor::run(&args, &data_dir);
    }

    match run(&args, &data_dir) {
        Ok(code) => code,
        Err(error) => {
            if args.ui_child.is_some() {
                // The supervisor owns the dialog; children only log
                // and signal the outcome via exit code.
                tracing::error!("fatal: {error:#}");
                eprintln!("notes-starter: {error:#}");
                if is_renderer_error(&error) {
                    return args::RENDERER_EXIT_CODE;
                }
                return 1;
            }
            error_dialog::report(&error, &data_dir);
            1
        }
    }
}

fn is_renderer_error(error: &anyhow::Error) -> bool {
    let text = format!("{error:#}").to_lowercase();
    [
        "opengl",
        "egui_glow",
        "glow",
        "wgpu",
        "adapter",
        "context creation",
    ]
    .iter()
    .any(|needle| text.contains(needle))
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
    let settings_snapshot = settings.clone();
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
    let app = app::NotesApp::new(
        rt,
        config.clone(),
        data_dir.to_path_buf(),
        settings,
        persist_settings,
        role,
        initial_url,
        label,
    )?;

    let options = eframe::NativeOptions {
        renderer: renderer_for(args),
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([880.0, 620.0])
            .with_min_inner_size([640.0, 440.0]),
        ..Default::default()
    };
    eframe::run_native(
        &config.lan.display_name,
        options,
        Box::new(move |creation| {
            theme::apply(&creation.egui_ctx);
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;

    // A fallback child that opened successfully remembers the
    // working renderer, so the next launch skips the failed one.
    if let Some(choice) = args.ui_child {
        if settings_snapshot.renderer.as_choice() != choice {
            let mut updated = settings_snapshot;
            updated.renderer = RendererPref::from_choice(choice);
            if let Err(e) = updated.save(data_dir) {
                tracing::warn!("could not save renderer preference: {e}");
            }
        }
    }
    Ok(0)
}

fn renderer_for(args: &args::Args) -> eframe::Renderer {
    #[cfg(windows)]
    {
        let choice = args
            .ui_child
            .or(args.renderer)
            .unwrap_or(RendererChoice::Glow);
        match choice {
            RendererChoice::Glow => eframe::Renderer::Glow,
            RendererChoice::Wgpu => eframe::Renderer::Wgpu,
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
