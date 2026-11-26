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

    // Generate or load ephemeral Ed25519 host key for public guest access
    let key = KeyPair::generate_ed25519().expect("Failed to generate Ed25519 host key");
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
