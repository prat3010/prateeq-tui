//! Russh Handler implementation managing PTY, sandboxing, and session channels.

use std::net::SocketAddr;
use async_trait::async_trait;
use russh::{
    server::{Auth, Handler, Msg, Session},
    Channel, ChannelId, Pty,
};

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

    async fn auth_password(&mut self, _user: &str, _password: &str) -> Result<Auth, Self::Error> {
        Ok(Auth::Accept)
    }

    // 2. Channel & PTY Allocation
    async fn channel_open_session(
        &mut self,
        _channel: Channel<Msg>,
        _session: &mut Session,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }

    async fn pty_request(
        &mut self,
        channel: ChannelId,
        _term: &str,
        col_width: u32,
        row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _modes: &[(Pty, u32)],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.term_width = col_width;
        self.term_height = row_height;
        session.channel_success(channel);
        Ok(())
    }

    async fn window_change_request(
        &mut self,
        _channel: ChannelId,
        col_width: u32,
        row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.term_width = col_width;
        self.term_height = row_height;
        Ok(())
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        // Accept virtual shell request (routes to in-memory Ratatui workspace, never a POSIX shell)
        session.channel_success(channel);
        Ok(())
    }

    async fn exec_request(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        tracing::warn!("Blocked arbitrary exec attempt: {:?}", String::from_utf8_lossy(data));
        session.channel_failure(channel);
        Ok(())
    }

    async fn subsystem_request(
        &mut self,
        channel: ChannelId,
        name: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        tracing::warn!("Blocked subsystem request: {:?}", name);
        session.channel_failure(channel);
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
