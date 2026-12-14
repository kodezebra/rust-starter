//! Windows renderer supervisor.
//!
//! A normal launch spawns the real UI in a child process with one
//! renderer (the saved preference first, Glow under `Auto`). If that
//! child dies creating its GL/DX context (exit code
//! [`RENDERER_EXIT_CODE`]) — the classic "OpenGL 2.0 required" failure
//! on basic display drivers, VMs and RDP — the supervisor relaunches
//! with the other renderer. The child that succeeds saves the
//! preference, so later launches go straight to the working renderer.
//! A fresh process per attempt is deliberate: a winit event loop /
//! GL context cannot be safely recreated in-process.
//!
//! Only the supervisor shows the final failure dialog; children log
//! details to `app.log` and exit with a code.

use crate::args::{Args, Mode, RENDERER_EXIT_CODE};
use crate::error_dialog;
use crate::settings::Settings;
use std::path::Path;
use std::process::Command;

pub fn run(args: &Args, data_dir: &Path) -> i32 {
    let settings = Settings::load(data_dir);
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => {
            error_dialog::report(
                &anyhow::anyhow!("could not locate own executable: {e}"),
                data_dir,
            );
            return 1;
        }
    };

    for choice in settings.renderer.order() {
        let mut command = Command::new(&exe);
        forward_args(&mut command, args);
        command.arg("--ui-child").arg(choice.as_str());
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(e) => {
                error_dialog::report(
                    &anyhow::anyhow!("could not start the app window: {e}"),
                    data_dir,
                );
                return 1;
            }
        };
        let status = match child.wait() {
            Ok(status) => status,
            Err(e) => {
                error_dialog::report(
                    &anyhow::anyhow!("the app window ended unexpectedly: {e}"),
                    data_dir,
                );
                return 1;
            }
        };
        match status.code() {
            Some(0) => return 0,
            Some(RENDERER_EXIT_CODE) => {
                tracing::warn!(
                    "{} renderer could not start, trying the other",
                    choice.as_str()
                );
                continue;
            }
            Some(code) => {
                error_dialog::report(
                    &anyhow::anyhow!(
                        "notes-starter could not start (code {code}). Details are in app.log."
                    ),
                    data_dir,
                );
                return code;
            }
            None => {
                error_dialog::report(
                    &anyhow::anyhow!(
                        "notes-starter was ended unexpectedly. Details are in app.log."
                    ),
                    data_dir,
                );
                return 1;
            }
        }
    }

    error_dialog::report(
        &anyhow::anyhow!(
            "The display driver could not start the window (OpenGL/DirectX). \
             Try updating the graphics driver. Details are in app.log."
        ),
        data_dir,
    );
    1
}

fn forward_args(command: &mut Command, args: &Args) {
    if let Some(mode) = args.mode {
        command.arg("--mode").arg(match mode {
            Mode::Host => "host",
            Mode::Client => "client",
            Mode::Standalone => "standalone",
        });
    }
    if let Some(dir) = &args.data_dir {
        command.arg("--data-dir").arg(dir);
    }
    if let Some(port) = args.port {
        command.arg("--port").arg(port.to_string());
    }
    if let Some(host) = &args.host_url {
        command.arg("--host").arg(host);
    }
    if let Some(name) = &args.name {
        command.arg("--name").arg(name);
    }
    // --check / --serve-only / --renderer / --ui-child never reach the
    // supervisor: those launches run directly in-process.
}
