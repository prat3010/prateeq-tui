//! Russh Server trait implementation with zero-auth public guest access.

use std::sync::Arc;
use async_trait::async_trait;
use russh::server::{Auth, Server, Session};
use russh_keys::key::KeyPair;
use crate::ssh::handler::ClientHandler;

#[derive(Clone)]
pub struct TuiServer {
    pub key: Arc<KeyPair>,
}

impl Server for TuiServer {
    type Handler = ClientHandler;

    fn new_client(&mut self, peer_addr: Option<std::net::SocketAddr>) -> Self::Handler {
        ClientHandler::new(peer_addr)
    }

    fn handle_session_error(&mut self, error: russh::Error) {
        tracing::debug!("SSH session ended or errored: {:?}", error);
    }
}
