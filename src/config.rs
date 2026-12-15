use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use ipnet::IpNet;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Addresses to listen on for incoming agent connections.
    pub listen: Vec<SocketAddr>,
    /// The Monrustic server to forward connections to: "host:port".
    pub upstream: String,
    /// Only allow connections from these CIDRs. Empty list = allow all sources.
    pub allowed_sources: Vec<IpNet>,
    /// Maximum number of concurrent forwarded connections.
    pub max_connections: usize,
    pub logging: Logging,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            listen: vec![
                "0.0.0.0:7071".parse().expect("valid address"),
                "[::]:7071".parse().expect("valid address"),
            ],
            upstream: String::new(),
            allowed_sources: Vec::new(),
            max_connections: 1024,
            logging: Logging::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Logging {
    /// error, warn, info, debug or trace (RUST_LOG overrides this).
    pub level: String,
}

impl Default for Logging {
    fn default() -> Self {
        Self { level: "info".into() }
    }
}

pub fn default_config_path() -> PathBuf {
    PathBuf::from("/etc/monrustic/forwarder.yaml")
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("reading config file {}", path.display()))?;
        let cfg: Config = serde_yml::from_str(&raw)
            .with_context(|| format!("parsing config file {}", path.display()))?;
        if cfg.upstream.trim().is_empty() {
            bail!("'upstream' must be set to the Monrustic server address (e.g. \"10.0.0.1:7071\")");
        }
        if cfg.listen.is_empty() {
            bail!("'listen' must have at least one address");
        }
        if cfg.max_connections == 0 {
            bail!("'max_connections' must be at least 1");
        }
        Ok(cfg)
    }
}
