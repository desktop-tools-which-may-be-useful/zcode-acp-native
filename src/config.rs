use std::env;
use std::path::PathBuf;

use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub root: PathBuf,
    pub binary: PathBuf,
    pub private: bool,
    pub take_over: bool,
}

fn env_path(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
}

pub fn default_root() -> PathBuf {
    if let Some(root) = env_path("ZCODE_ACP_SERVER_ROOT") {
        return root;
    }
    if let Some(base) = env_path("ZCODE_DATA_BASE_DIR") {
        return base.join(".zcode/server");
    }
    let home = env_path("HOME").unwrap_or_else(|| PathBuf::from("/"));
    home.join(".zcode/server")
}

pub fn resolve(
    server_root: Option<PathBuf>,
    zcode_server: Option<PathBuf>,
    private: bool,
    take_over: bool,
) -> Result<Config> {
    let root = server_root.unwrap_or_else(default_root);
    if !root.is_absolute() {
        bail!("--server-root must be an absolute path: {}", root.display());
    }
    let binary = zcode_server
        .or_else(|| env_path("ZCODE_SERVER_BIN"))
        .unwrap_or_else(|| PathBuf::from("zcode-server"));
    let private = private || env::var_os("MULTI_INSTANCE").is_some_and(|v| !v.is_empty());
    let take_over = take_over
        || env::var("ZCODE_ACP_TAKE_OVER")
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
    Ok(Config {
        root,
        binary,
        private,
        take_over,
    })
}

pub fn binary_path(config: &Config) -> PathBuf {
    if config.binary.is_absolute() {
        return config.binary.clone();
    }
    let Some(path) = env::var_os("PATH") else {
        return config.binary.clone();
    };
    for dir in env::split_paths(&path) {
        let candidate = dir.join(&config.binary);
        if candidate.is_file() {
            return candidate;
        }
    }
    config.binary.clone()
}
