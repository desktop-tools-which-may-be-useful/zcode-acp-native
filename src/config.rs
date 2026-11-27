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

pub fn is_our_instance(value: Option<&str>) -> bool {
    let Some(value) = value else {
        return false;
    };
    let Some((app, instance)) = value.split_once('/') else {
        return false;
    };
    app == "zcode-acp-native" && !instance.is_empty()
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
    // The multi-instance launcher exports MULTI_INSTANCE=<app>/<instance> to
    // everything it starts. A WebMux daemon may itself have been launched from
    // an unrelated app's sandbox (for example codebuddy-acp/2), and that env
    // leaks into every ACP child. Only our own app key means private mode.
    let private = private || is_our_instance(env::var("MULTI_INSTANCE").ok().as_deref());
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

#[cfg(test)]
mod tests {
    use super::is_our_instance;

    #[test]
    fn only_our_own_app_key_means_private() {
        assert!(!is_our_instance(None));
        assert!(!is_our_instance(Some("codebuddy-acp/2")));
        assert!(!is_our_instance(Some("zcode-acp/1")));
        assert!(!is_our_instance(Some("zcode-acp-native")));
        assert!(is_our_instance(Some("zcode-acp-native/1")));
        assert!(is_our_instance(Some("zcode-acp-native/8")));
    }
}
