//! Russh Server trait implementation with zero-auth public guest access.

use std::sync::{atomic::AtomicUsize, Arc};
use russh::server::Server;
use russh_keys::key::KeyPair;
use crate::ssh::handler::ClientHandler;

#[derive(Clone)]
pub struct TuiServer {
    #[allow(dead_code)]
    pub key: Arc<KeyPair>,
    pub active_sessions: Arc<AtomicUsize>,
}

impl Server for TuiServer {
    type Handler = ClientHandler;

    fn new_client(&mut self, peer_addr: Option<std::net::SocketAddr>) -> Self::Handler {
        ClientHandler::new(peer_addr, self.active_sessions.clone())
    }

    fn handle_session_error(&mut self, error: <Self::Handler as russh::server::Handler>::Error) {
        tracing::debug!("SSH session ended or errored: {:?}", error);
    }
}
