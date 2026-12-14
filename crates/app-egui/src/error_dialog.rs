use std::path::Path;

/// Last-resort startup failure reporting: log file + stderr always,
/// native dialog on Windows (where a double-clicked exe has no
/// visible console). Never used during `--check` runs.
pub fn report(error: &anyhow::Error, data_dir: &Path) {
    let log_path = crate::logging::log_path(data_dir);
    tracing::error!("fatal: {error:#}");
    eprintln!("notes-starter: {error:#}");
    eprintln!("notes-starter: details saved to {}", log_path.display());

    let is_check = std::env::args().any(|a| a == "--check" || a == "--help");
    if is_check {
        return;
    }
    #[cfg(windows)]
    {
        let description = format!(
            "{error:#}\n\nDetails were saved to:\n{}",
            log_path.display()
        );
        rfd::MessageDialog::new()
            .set_title("Notes Starter could not start")
            .set_description(description)
            .show();
    }
    #[cfg(not(windows))]
    {
        let _ = log_path;
    }
}
