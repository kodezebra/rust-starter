use std::io::Write;
use std::path::{Path, PathBuf};
use tracing_appender::non_blocking::WorkerGuard;

pub fn log_path(data_dir: &Path) -> PathBuf {
    data_dir.join("app.log")
}

fn panic_path(data_dir: &Path) -> PathBuf {
    data_dir.join("panic.log")
}

/// File logging for the whole process. Returns the guard that must
/// stay alive until exit; fall back to stderr-only if the file
/// cannot be opened (logging must never stop the app starting).
pub fn init(data_dir: &Path) -> Option<WorkerGuard> {
    if let Err(e) = std::fs::create_dir_all(data_dir) {
        eprintln!("notes-starter: data dir unavailable ({e}); logging to stderr only");
        return None;
    }
    install_panic_hook(panic_path(data_dir));
    let appender = tracing_appender::rolling::never(data_dir, "app.log");
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_writer(writer)
        .with_env_filter(filter)
        .try_init();
    tracing::info!(
        "notes-starter {} logging to {}",
        env!("CARGO_PKG_VERSION"),
        log_path(data_dir).display()
    );
    Some(guard)
}

fn install_panic_hook(path: PathBuf) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic".to_string()
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "?".into());
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(file, "panic at {location}: {payload}");
        }
        previous(info);
    }));
}
