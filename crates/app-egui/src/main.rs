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
mod theme;

use lan_net::discovery;
use settings::{initial_role, Role, Settings};
use std::path::PathBuf;

fn main() {
    let code = match run() {
        Ok(code) => code,
        Err(error) => {
            error_dialog::report(&error, &data_dir_hint());
            1
        }
    };
    std::process::exit(code);
}

fn run() -> anyhow::Result<i32> {
    let args = args::parse()?;
    let data_dir = args
        .data_dir
        .clone()
        .unwrap_or_else(app_core::config::default_data_dir);
    let _logging_guard = logging::init(&data_dir);

    let mut config = app_core::ProductConfig::notes_example();
    if let Some(port) = args.port {
        config.lan.port = port;
    }

    let settings = Settings::load(&data_dir);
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
        let ok = diagnostics::run_check(&rt, &config, &data_dir, role, client_base);
        return Ok(if ok { 0 } else { 1 });
    }

    if args.serve_only {
        if role != Some(Role::Host) {
            anyhow::bail!("--serve-only needs the host role (--mode host or a saved host role)");
        }
        diagnostics::serve_only(&rt, &config, &data_dir, &label)?;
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
        data_dir,
        settings,
        persist_settings,
        role,
        initial_url,
        label,
    )?;

    let options = eframe::NativeOptions {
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
    Ok(0)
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
