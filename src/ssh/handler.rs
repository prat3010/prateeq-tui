//! Russh Handler implementation managing PTY, sandboxing, and session channels.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use async_trait::async_trait;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::{Terminal, TerminalOptions, Viewport};
use russh::{
    server::{Auth, Handler, Msg, Session},
    Channel, ChannelId, CryptoVec, Pty,
};

use crate::app::App;
use crate::config::{MAX_CONCURRENT_SSH_SESSIONS, SESSION_IDLE_TIMEOUT_SECS, SNAKE_TICK_RATE_MS};
use crate::ui;

#[derive(Clone)]
struct SshWriter(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for SshWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut lock) = self.0.lock() {
            lock.extend_from_slice(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub struct ClientHandler {
    pub peer_addr: Option<SocketAddr>,
    pub term_width: Arc<RwLock<u16>>,
    pub term_height: Arc<RwLock<u16>>,
    pub active_sessions: Arc<AtomicUsize>,
    pub in_session: bool,
    pub input_tx: Option<tokio::sync::mpsc::Sender<Vec<u8>>>,
}

impl ClientHandler {
    pub fn new(peer_addr: Option<SocketAddr>, active_sessions: Arc<AtomicUsize>) -> Self {
        Self {
            peer_addr,
            term_width: Arc::new(RwLock::new(80)),
            term_height: Arc::new(RwLock::new(24)),
            active_sessions,
            in_session: false,
            input_tx: None,
        }
    }
}

impl Drop for ClientHandler {
    fn drop(&mut self) {
        if self.in_session {
            self.active_sessions.fetch_sub(1, Ordering::SeqCst);
            tracing::info!(
                "SSH session ended for peer {:?}. Active sessions remaining: {}",
                self.peer_addr,
                self.active_sessions.load(Ordering::Relaxed)
            );
        }
    }
}

#[async_trait]
impl Handler for ClientHandler {
    type Error = russh::Error;

    // 1. Zero-Auth Public Guest Entry with concurrency rate limit
    async fn auth_none(&mut self, _user: &str) -> Result<Auth, Self::Error> {
        let current = self.active_sessions.load(Ordering::Relaxed);
        if current >= MAX_CONCURRENT_SSH_SESSIONS {
            tracing::warn!(
                "Rejecting SSH guest connection: Max concurrent sessions limit reached ({}/{})",
                current,
                MAX_CONCURRENT_SSH_SESSIONS
            );
            return Ok(Auth::Reject { proceed_with_methods: None });
        }
        Ok(Auth::Accept)
    }

    async fn auth_password(&mut self, _user: &str, _password: &str) -> Result<Auth, Self::Error> {
        let current = self.active_sessions.load(Ordering::Relaxed);
        if current >= MAX_CONCURRENT_SSH_SESSIONS {
            tracing::warn!(
                "Rejecting SSH guest connection: Max concurrent sessions limit reached ({}/{})",
                current,
                MAX_CONCURRENT_SSH_SESSIONS
            );
            return Ok(Auth::Reject { proceed_with_methods: None });
        }
        Ok(Auth::Accept)
    }

    // 2. Channel & PTY Allocation
    async fn channel_open_session(
        &mut self,
        _channel: Channel<Msg>,
        _session: &mut Session,
    ) -> Result<bool, Self::Error> {
        let current = self.active_sessions.fetch_add(1, Ordering::SeqCst);
        if current >= MAX_CONCURRENT_SSH_SESSIONS {
            self.active_sessions.fetch_sub(1, Ordering::SeqCst);
            tracing::warn!("Rejecting channel session: max concurrent active sessions exceeded");
            return Ok(false);
        }
        self.in_session = true;
        tracing::info!(
            "Opened new SSH virtual terminal session for {:?}. Active count: {}",
            self.peer_addr,
            current + 1
        );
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
        if let Ok(mut w) = self.term_width.write() {
            *w = (col_width as u16).max(40);
        }
        if let Ok(mut h) = self.term_height.write() {
            *h = (row_height as u16).max(15);
        }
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
        if let Ok(mut w) = self.term_width.write() {
            *w = (col_width as u16).max(40);
        }
        if let Ok(mut h) = self.term_height.write() {
            *h = (row_height as u16).max(15);
        }
        Ok(())
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel);

        let handle = session.handle();
        let (tx, rx) = tokio::sync::mpsc::channel::<Vec<u8>>(64);
        self.input_tx = Some(tx);

        let width_arc = self.term_width.clone();
        let height_arc = self.term_height.clone();
        let peer_ip = self.peer_addr.map(|a| a.ip().to_string());

        tokio::spawn(async move {
            if let Err(e) = run_virtual_session(handle, channel, width_arc, height_arc, rx, peer_ip).await {
                tracing::debug!("Virtual SSH session completed or terminated: {:?}", e);
            }
        });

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
        data: &[u8],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        if let Some(tx) = &self.input_tx {
            let _ = tx.try_send(data.to_vec());
        }
        Ok(())
    }
}

/// Runs the isolated virtual terminal event and rendering loop for an active SSH guest.
async fn run_virtual_session(
    mut handle: russh::server::Handle,
    channel: ChannelId,
    width_arc: Arc<RwLock<u16>>,
    height_arc: Arc<RwLock<u16>>,
    mut input_rx: tokio::sync::mpsc::Receiver<Vec<u8>>,
    peer_ip: Option<String>,
) -> anyhow::Result<()> {
    // 1. Enter alternate screen buffer, hide cursor, and clear screen
    let init_seq = b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H";
    let _ = handle.data(channel, CryptoVec::from_slice(init_seq)).await;

    // 2. Setup in-memory Ratatui terminal
    let output_buf = Arc::new(Mutex::new(Vec::new()));
    let writer = SshWriter(output_buf.clone());
    let backend = CrosstermBackend::new(writer);

    let (initial_w, initial_h) = {
        let w = width_arc.read().map(|g| *g).unwrap_or(80);
        let h = height_arc.read().map(|g| *g).unwrap_or(24);
        (w, h)
    };

    let options = TerminalOptions {
        viewport: Viewport::Fixed(Rect::new(0, 0, initial_w, initial_h)),
    };
    let mut terminal = Terminal::with_options(backend, options)?;

    // 3. Initialize application state
    let mut app = App::new(true, peer_ip);
    let mut last_tick = std::time::Instant::now();
    let tick_rate = Duration::from_millis(SNAKE_TICK_RATE_MS);
    let mut last_activity = std::time::Instant::now();
    let idle_timeout = Duration::from_secs(SESSION_IDLE_TIMEOUT_SECS);

    // Non-blocking concurrent initial data fetch
    let (init_tx, mut init_rx) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let api_client = crate::api::ApiClient::new();
        let lb_client = crate::api::LeaderboardClient::new();
        let ((projects, is_offline), (profile, _), latency_ms, lb) = tokio::join!(
            api_client.fetch_projects(),
            api_client.fetch_profile(),
            api_client.check_latency(),
            lb_client.fetch_leaderboard(),
        );
        let _ = init_tx.send((projects, is_offline, profile, latency_ms, lb));
    });

    // AI streaming channels
    let (chat_tx, mut chat_rx) = tokio::sync::mpsc::channel::<crate::api::ChatStreamEvent>(64);

    let mut current_w = initial_w;
    let mut current_h = initial_h;

    // Initial render
    terminal.draw(|f| ui::render(f, &app))?;
    flush_output(&mut handle, channel, &output_buf).await?;

    // 4. Main Event Loop (~60 FPS)
    let mut interval = tokio::time::interval(Duration::from_millis(16));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = interval.tick() => {
                // Check if terminal size changed
                let new_w = width_arc.read().map(|g| *g).unwrap_or(current_w);
                let new_h = height_arc.read().map(|g| *g).unwrap_or(current_h);
                if new_w != current_w || new_h != current_h {
                    current_w = new_w;
                    current_h = new_h;
                    terminal.resize(Rect::new(0, 0, current_w, current_h))?;
                    terminal.clear()?;
                    terminal.draw(|f| ui::render(f, &app))?;
                    flush_output(&mut handle, channel, &output_buf).await?;
                }

                // Apply initial network data when ready
                let mut init_updated = false;
                if let Ok((projects, is_offline, profile, latency_ms, lb)) = init_rx.try_recv() {
                    app.projects = projects;
                    app.is_offline = is_offline;
                    app.profile = profile;
                    app.latency_ms = latency_ms;
                    if let Some(lb) = lb {
                        app.leaderboard = lb.leaderboard;
                    }
                    init_updated = true;
                }

                // Drain AI streaming events
                let mut ai_updated = false;
                while let Ok(event) = chat_rx.try_recv() {
                    ai_updated = true;
                    match event {
                        crate::api::ChatStreamEvent::Delta(delta) => app.append_ai_delta(&delta),
                        crate::api::ChatStreamEvent::Done => app.finish_ai_stream(),
                        crate::api::ChatStreamEvent::Error(err) => app.set_ai_error(&err),
                    }
                }

                // Game tick loop
                let mut ticked = false;
                if last_tick.elapsed() >= tick_rate {
                    app.tick();
                    last_tick = std::time::Instant::now();
                    ticked = true;
                }

                if ticked || ai_updated || init_updated {
                    terminal.draw(|f| ui::render(f, &app))?;
                    flush_output(&mut handle, channel, &output_buf).await?;
                }

                // Inactivity watchdog
                if last_activity.elapsed() >= idle_timeout {
                    let banner = b"\r\n\x1b[33m[prateeq-tui] Session closed due to 5 minutes of inactivity. Reconnect: ssh prateeq.in\x1b[0m\r\n";
                    let _ = handle.data(channel, CryptoVec::from_slice(banner)).await;
                    break;
                }

                if app.should_quit {
                    break;
                }
            }
            maybe_data = input_rx.recv() => {
                match maybe_data {
                    Some(bytes) => {
                        last_activity = std::time::Instant::now();
                        let key_events = parse_ssh_input(&bytes);
                        for key in key_events {
                            app.handle_key(key);
                        }

                        // Spawn async SSE streaming task if user submitted a prompt
                        if let Some(user_query) = app.pending_ai_query.take() {
                            let tx = chat_tx.clone();
                            let history = app.chat_messages.clone();
                            tokio::spawn(async move {
                                crate::api::stream_ai_chat(user_query, history, tx).await;
                            });
                        }

                        terminal.draw(|f| ui::render(f, &app))?;
                        flush_output(&mut handle, channel, &output_buf).await?;

                        if app.should_quit {
                            break;
                        }
                    }
                    None => {
                        // Client closed channel or disconnected
                        break;
                    }
                }
            }
        }
    }

    // 5. Restore terminal and close session cleanly
    let exit_seq = b"\x1b[?25h\x1b[?1049l\r\n";
    let _ = handle.data(channel, CryptoVec::from_slice(exit_seq)).await;
    let _ = handle.close(channel).await;

    Ok(())
}

async fn flush_output(
    handle: &mut russh::server::Handle,
    channel: ChannelId,
    buf_arc: &Arc<Mutex<Vec<u8>>>,
) -> anyhow::Result<()> {
    let bytes = {
        if let Ok(mut lock) = buf_arc.lock() {
            std::mem::take(&mut *lock)
        } else {
            Vec::new()
        }
    };
    if !bytes.is_empty() {
        let _ = handle.data(channel, CryptoVec::from_slice(&bytes)).await;
    }
    Ok(())
}

/// Parses raw terminal bytes from SSH client into crossterm KeyEvent objects.
pub fn parse_ssh_input(bytes: &[u8]) -> Vec<KeyEvent> {
    let mut events = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];

        if b == 0x1b {
            // ANSI escape sequence prefix
            if i + 1 < bytes.len() && bytes[i + 1] == b'[' {
                if i + 2 < bytes.len() {
                    match bytes[i + 2] {
                        b'A' => {
                            events.push(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
                            i += 3;
                            continue;
                        }
                        b'B' => {
                            events.push(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
                            i += 3;
                            continue;
                        }
                        b'C' => {
                            events.push(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
                            i += 3;
                            continue;
                        }
                        b'D' => {
                            events.push(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
                            i += 3;
                            continue;
                        }
                        b'Z' => {
                            events.push(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
                            i += 3;
                            continue;
                        }
                        _ => {}
                    }
                }
            }
            events.push(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
            i += 1;
        } else if b == 0x03 {
            // Ctrl+C
            events.push(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
            i += 1;
        } else if b == b'\t' {
            events.push(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
            i += 1;
        } else if b == b'\r' || b == b'\n' {
            events.push(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            i += 1;
        } else if b == 0x7f || b == 0x08 {
            events.push(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
            i += 1;
        } else {
            // UTF-8 character decoding
            if let Ok(s) = std::str::from_utf8(&bytes[i..]) {
                if let Some(c) = s.chars().next() {
                    if !c.is_control() {
                        events.push(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
                        i += c.len_utf8();
                        continue;
                    }
                }
            }
            i += 1;
        }
    }

    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ssh_input_navigation_and_control() {
        // Tab
        let events = parse_ssh_input(b"\t");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].code, KeyCode::Tab);

        // Shift+Tab (\x1b[Z)
        let events = parse_ssh_input(b"\x1b[Z");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].code, KeyCode::BackTab);

        // Arrows
        assert_eq!(parse_ssh_input(b"\x1b[A")[0].code, KeyCode::Up);
        assert_eq!(parse_ssh_input(b"\x1b[B")[0].code, KeyCode::Down);
        assert_eq!(parse_ssh_input(b"\x1b[C")[0].code, KeyCode::Right);
        assert_eq!(parse_ssh_input(b"\x1b[D")[0].code, KeyCode::Left);

        // Ctrl+C
        let events = parse_ssh_input(b"\x03");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].code, KeyCode::Char('c'));
        assert!(events[0].modifiers.contains(KeyModifiers::CONTROL));

        // Enter and Backspace
        assert_eq!(parse_ssh_input(b"\r")[0].code, KeyCode::Enter);
        assert_eq!(parse_ssh_input(b"\x7f")[0].code, KeyCode::Backspace);

        // Numbers & Characters
        assert_eq!(parse_ssh_input(b"1")[0].code, KeyCode::Char('1'));
        assert_eq!(parse_ssh_input(b"q")[0].code, KeyCode::Char('q'));
        assert_eq!(parse_ssh_input(b"?")[0].code, KeyCode::Char('?'));
    }
}
