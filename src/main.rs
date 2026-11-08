//! prateeq-tui — Sovereign Rust Terminal & Public SSH Daemon.

mod api;
mod app;
mod config;
mod game;
mod ssh;
mod ui;

use std::io::{stdout, Stdout};
use std::time::Duration;
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::app::App;
use crate::config::SNAKE_TICK_RATE_MS;

#[derive(Parser, Debug)]
#[command(name = "prateeq-tui")]
#[command(author = "Prateek Sharma <prateeqsharma@gmail.com>")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "Sovereign Rust TUI & Public SSH Daemon (ssh prateeq.in)", long_about = None)]
struct Cli {
    /// Start the public SSH 2.0 daemon
    #[arg(short, long)]
    serve: bool,

    /// Bind host for SSH daemon
    #[arg(long, default_value = "0.0.0.0")]
    host: String,

    /// Bind port for SSH daemon
    #[arg(short, long, default_value_t = 2222)]
    port: u16,

    /// Run as a direct local terminal client
    #[arg(short, long)]
    local: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .init();

    let cli = Cli::parse();

    // 2. Select execution mode
    if cli.serve {
        tracing::info!("Launching prateeq-tui in SSH Daemon Mode...");
        ssh::run_ssh_server(&cli.host, cli.port).await?;
    } else {
        tracing::info!("Launching prateeq-tui in Local Workstation Mode...");
        run_local_tui().await?;
    }

    Ok(())
}

/// Runs the interactive local TUI with crossterm raw mode and alternate screen.
async fn run_local_tui() -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(false, None);
    let mut last_tick = std::time::Instant::now();
    let tick_rate = Duration::from_millis(SNAKE_TICK_RATE_MS);

    // Initial background data fetch
    let api_client = api::ApiClient::new();
    let (projects, is_offline) = api_client.fetch_projects().await;
    app.projects = projects;
    app.is_offline = is_offline;
    app.latency_ms = api_client.check_latency().await;

    // Leaderboard fetch
    let lb_client = api::LeaderboardClient::new();
    if let Some(lb) = lb_client.fetch_leaderboard().await {
        app.leaderboard = lb.leaderboard;
    }

    // Main event and render loop
    loop {
        terminal.draw(|f| ui::render(f, &app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_millis(0));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    app.handle_key(key);
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.tick();
            last_tick = std::time::Instant::now();
        }

        if app.should_quit {
            break;
        }
    }

    // Graceful terminal restoration
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
