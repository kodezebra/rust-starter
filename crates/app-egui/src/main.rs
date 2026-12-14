mod adapter;
mod app;
mod args;
mod components;
mod screens;
mod theme;

use adapter::NotesAdapter;
use app::NotesApp;
use args::Mode;
use lan_net::discovery;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let args = args::parse()?;
    let data_dir = args
        .data_dir
        .clone()
        .unwrap_or_else(app_core::config::default_data_dir);
    std::fs::create_dir_all(&data_dir)?;

    let mut config = app_core::ProductConfig::notes_example();
    if let Some(port) = args.port {
        config.lan.port = port;
    }
    let label = args.name.clone().unwrap_or_else(discovery::local_host_name);

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    let is_host = args.mode == Mode::Host;
    let (adapter, pairing, host_db, advertiser) = if is_host {
        let (state, router) = app_core::host::build_host(config.clone(), &data_dir, label.clone())
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let service = state.service.clone();
        let pairing = state.pairing.clone();
        let db = state.db.clone();
        let addr = config.bind_addr();
        let advertiser = if config.lan.port != 0 {
            match discovery::advertise(&config.lan, &state.host_id, &label) {
                Ok(advertiser) => Some(advertiser),
                Err(e) => {
                    tracing::warn!("mDNS unavailable, manual address still works: {e}");
                    None
                }
            }
        } else {
            None
        };
        rt.spawn(async move {
            if let Err(e) = lan_net::server::serve(router, addr).await {
                tracing::error!("host server stopped: {e}");
            }
        });
        (
            Some(NotesAdapter::Local(service)),
            Some(pairing),
            Some(db),
            advertiser,
        )
    } else {
        (None, None, None, None)
    };
    let initial_url = if is_host {
        String::new()
    } else {
        args.host_url.clone().unwrap_or_default()
    };
    let app = NotesApp::new(
        rt,
        config.clone(),
        data_dir,
        is_host,
        label.clone(),
        label,
        adapter,
        pairing,
        host_db,
        advertiser,
        initial_url,
    );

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
    .map_err(|e| anyhow::anyhow!("{e}"))
}
