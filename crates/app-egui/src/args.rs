use anyhow::{bail, Result};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RendererChoice {
    Glow,
    Wgpu,
}

impl RendererChoice {
    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "glow" => Ok(Self::Glow),
            "wgpu" => Ok(Self::Wgpu),
            other => bail!("--renderer must be glow or wgpu, got {other}"),
        }
    }

    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Glow => "glow",
            Self::Wgpu => "wgpu",
        }
    }
}

/// Exit code a `--ui-child` process uses for renderer-init failures,
/// signalling the Windows supervisor to try the other renderer.
pub const RENDERER_EXIT_CODE: i32 = 42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Host,
    Client,
    Standalone,
}

#[derive(Clone, Debug, Default)]
pub struct Args {
    /// Developer override only; end users pick in the first-run UI.
    pub mode: Option<Mode>,
    pub data_dir: Option<PathBuf>,
    pub port: Option<u16>,
    pub host_url: Option<String>,
    pub name: Option<String>,
    pub check: bool,
    /// Developer/support mode: run the host server without a window.
    pub serve_only: bool,
    /// Support override; normal launches go through the Windows
    /// renderer supervisor (glow first, wgpu fallback).
    pub renderer: Option<RendererChoice>,
    /// Set only by the supervisor when it spawns a UI child process.
    pub ui_child: Option<RendererChoice>,
}

/// Hand-rolled on purpose: a handful of flags do not justify a CLI framework.
pub fn parse() -> Result<Args> {
    let mut args = Args::default();
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        let mut value = |name: &str| -> Result<String> {
            iter.next()
                .ok_or_else(|| anyhow::anyhow!("{name} needs a value"))
        };
        match flag.as_str() {
            "--mode" => {
                args.mode = Some(match value("--mode")?.as_str() {
                    "host" => Mode::Host,
                    "client" => Mode::Client,
                    "standalone" => Mode::Standalone,
                    other => bail!("--mode must be host, client or standalone, got {other}"),
                })
            }
            "--port" => args.port = Some(value("--port")?.parse()?),
            "--data-dir" => args.data_dir = Some(PathBuf::from(value("--data-dir")?)),
            "--host" => args.host_url = Some(value("--host")?),
            "--name" => args.name = Some(value("--name")?),
            "--check" => args.check = true,
            "--serve-only" => args.serve_only = true,
            "--renderer" => args.renderer = Some(RendererChoice::parse(&value("--renderer")?)?),
            "--ui-child" => args.ui_child = Some(RendererChoice::parse(&value("--ui-child")?)?),
            "-h" | "--help" => {
                println!("Usage: notes-starter [--mode host|client|standalone] [--port N] [--data-dir PATH] [--host URL] [--name LABEL] [--check] [--serve-only] [--renderer glow|wgpu]");
                println!("End users need no flags: the first-run picker sets everything up.");
                std::process::exit(0);
            }
            other => bail!("unknown argument: {other}"),
        }
    }
    Ok(args)
}
