//! Russh Handler implementation managing PTY, sandboxing, and session channels.

use std::net::SocketAddr;
use async_trait::async_trait;
use russh::{
    server::{Auth, Handler, Session},
    Channel, ChannelId, CryptoVec,
};
use russh_keys::key::PublicKey;

pub struct ClientHandler {
    pub peer_addr: Option<SocketAddr>,
    pub term_width: u32,
    pub term_height: u32,
}

impl ClientHandler {
    pub fn new(peer_addr: Option<SocketAddr>) -> Self {
        Self {
            peer_addr,
            term_width: 80,
            term_height: 24,
        }
    }
}

#[async_trait]
impl Handler for ClientHandler {
    type Error = russh::Error;

    // 1. Zero-Auth Public Guest Entry
    async fn auth_none(&mut self, _user: &str) -> Result<Auth, Self::Error> {
        Ok(Auth::Accept)
    }

    async fn auth_publickey(&mut self, _user: &str, _public_key: &PublicKey) -> Result<Auth, Self::Error> {
        Ok(Auth::Accept)
    }

    async fn auth_password(&mut self, _user: &str, _password: &str) -> Result<Auth, Self::Error> {
        Ok(Auth::Accept)
    }

    // 2. Channel & PTY Allocation
    async fn channel_open_session(
        &mut self,
        _channel: Channel<russh::server::Msg>,
        _session: &mut Session,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }

    async fn channel_request(
        &mut self,
        channel: ChannelId,
        req: russh::ChannelRequest,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        match req {
            russh::ChannelRequest::Pty {
                term: _,
                col_width,
                row_height,
                pix_width: _,
                pix_height: _,
                modes: _,
            } => {
                self.term_width = col_width;
                self.term_height = row_height;
                session.channel_success(channel)?;
            }
            russh::ChannelRequest::WindowChange {
                col_width,
                row_height,
                pix_width: _,
                pix_height: _,
            } => {
                self.term_width = col_width;
                self.term_height = row_height;
            }
            russh::ChannelRequest::Shell => {
                // Accept virtual shell request (which routes to Ratatui, never /bin/sh)
                session.channel_success(channel)?;
            }
            russh::ChannelRequest::Exec { command } => {
                tracing::warn!("Blocked arbitrary exec attempt: {:?}", command);
                session.channel_failure(channel)?;
            }
            russh::ChannelRequest::Subsystem { name } => {
                tracing::warn!("Blocked subsystem request: {:?}", name);
                session.channel_failure(channel)?;
            }
            _ => {
                session.channel_failure(channel)?;
            }
        }
        Ok(())
    }

    async fn data(
        &mut self,
        _channel: ChannelId,
        _data: &[u8],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        // Forward data bytes to the active virtual terminal state machine
        Ok(())
    }
}
