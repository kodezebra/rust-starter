use anyhow::{bail, Result};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Host,
    Client,
}

#[derive(Clone, Debug)]
pub struct Args {
    pub mode: Mode,
    pub data_dir: Option<PathBuf>,
    pub port: Option<u16>,
    pub host_url: Option<String>,
    pub name: Option<String>,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            mode: Mode::Host,
            data_dir: None,
            port: None,
            host_url: None,
            name: None,
        }
    }
}

/// Hand-rolled on purpose: four flags do not justify a CLI framework.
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
                args.mode = match value("--mode")?.as_str() {
                    "host" => Mode::Host,
                    "client" => Mode::Client,
                    other => bail!("--mode must be host or client, got {other}"),
                }
            }
            "--port" => args.port = Some(value("--port")?.parse()?),
            "--data-dir" => args.data_dir = Some(PathBuf::from(value("--data-dir")?)),
            "--host" => args.host_url = Some(value("--host")?),
            "--name" => args.name = Some(value("--name")?),
            "-h" | "--help" => {
                println!("Usage: notes-starter [--mode host|client] [--port N] [--data-dir PATH] [--host URL] [--name LABEL]");
                std::process::exit(0);
            }
            other => bail!("unknown argument: {other}"),
        }
    }
    Ok(args)
}
