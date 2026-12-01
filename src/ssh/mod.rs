//! SSH 2.0 Daemon module powered by russh.

pub mod handler;
pub mod server;

use std::sync::Arc;
use russh::server::Server;
use russh_keys::key::KeyPair;
pub use server::TuiServer;

pub async fn run_ssh_server(host: &str, port: u16) -> anyhow::Result<()> {
    tracing::info!("Initializing Sovereign SSH Server on {}:{}", host, port);

    let mut config = russh::server::Config::default();
    config.inactivity_timeout = Some(std::time::Duration::from_secs(crate::config::SESSION_IDLE_TIMEOUT_SECS));
    config.auth_rejection_time = std::time::Duration::from_secs(1);

    // Load persistent Ed25519 host key if present, otherwise generate & persist
    let key_path = std::env::var("PRATEEQ_TUI_HOST_KEY")
        .unwrap_or_else(|_| "/tmp/prateeq-tui-host-ed25519.pem".to_string());
    let key = load_or_generate_host_key(&key_path)?;
    config.keys.push(key.clone());

    let active_sessions = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut server = TuiServer {
        key: Arc::new(key),
        active_sessions,
    };

    let bind_addr = format!("{}:{}", host, port);
    tracing::info!("Listening for public SSH connections at ssh://{}", bind_addr);
    server.run_on_address(Arc::new(config), (host, port)).await?;

    Ok(())
}

fn load_or_generate_host_key(path: &str) -> anyhow::Result<KeyPair> {
    let key_path = std::path::Path::new(path);
    if key_path.exists() {
        match russh_keys::load_secret_key(key_path, None) {
            Ok(k) => {
                tracing::info!("Loaded persistent SSH host key from {}", path);
                return Ok(k);
            }
            Err(e) => {
                tracing::warn!("Failed to load SSH host key from {}: {}; regenerating", path, e);
            }
        }
    }
    let key = KeyPair::generate_ed25519()
        .ok_or_else(|| anyhow::anyhow!("Failed to generate Ed25519 host key"))?;
    if let Some(parent) = key_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::File::create(key_path) {
        if russh_keys::encode_pkcs8_pem(&key, &mut file).is_ok() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(key_path, std::fs::Permissions::from_mode(0o600));
            }
            tracing::info!("Persisted new SSH host key to {}", path);
        }
    }
    Ok(key)
}
