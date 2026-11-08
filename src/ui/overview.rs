//! Overview and Systems Telemetry View.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use crate::app::App;
use crate::ui::projects::osc8_link;

pub fn render_overview(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(52), // Bio & Philosophy
            Constraint::Percentage(48), // Cloud Telemetry
        ])
        .split(area);

    // Left: Bio & Philosophy
    let profile = &app.profile;
    let web_url = profile.website.as_deref().unwrap_or("https://prateeq.in");
    let gh_url = profile.github.as_deref().unwrap_or("https://github.com/prat3010");
    let li_url = profile.linkedin.as_deref().unwrap_or("https://linkedin.com/in/freshlimevodka");
    let email_addr = profile.email.as_deref().unwrap_or("prateeqsharma@gmail.com");
    let mailto_url = format!("mailto:{}", email_addr);

    let bio_text = vec![
        Line::from(vec![
            Span::styled(
                profile.name.as_deref().unwrap_or("Prateek Sharma"),
                Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" — "),
            Span::styled(
                profile.headline.as_deref().unwrap_or("Systems Architect & Forward Deployed AI Engineer"),
                Style::default().fg(app.theme.accent_secondary),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("CORE PHILOSOPHIES:", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• The Ponytail Principle: ", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
            Span::raw("Simplicity is king. Deletion > Addition. Clean native code over 50MB of bloated npm packages."),
        ]),
        Line::from(vec![
            Span::styled("• Production Truth: ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::raw("Zero synthetic mock toys. Every button connects to real database tables, and errors fail with honesty."),
        ]),
        Line::from(vec![
            Span::styled("• Sovereign Inference: ", Style::default().fg(app.theme.accent_warning).add_modifier(Modifier::BOLD)),
            Span::raw("Local-first pgvector and Ollama embeddings for zero token costs, strict RLS multi-tenancy, and data privacy."),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("CONNECT & VERIFY (OSC 8 Hyperlinks):", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• Web:      ", Style::default().fg(app.theme.text_muted)),
            Span::styled(osc8_link(web_url, web_url), Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::UNDERLINED)),
        ]),
        Line::from(vec![
            Span::styled("• GitHub:   ", Style::default().fg(app.theme.text_muted)),
            Span::styled(osc8_link(gh_url, gh_url), Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::UNDERLINED)),
        ]),
        Line::from(vec![
            Span::styled("• LinkedIn: ", Style::default().fg(app.theme.text_muted)),
            Span::styled(osc8_link(li_url, li_url), Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::UNDERLINED)),
        ]),
        Line::from(vec![
            Span::styled("• Email:    ", Style::default().fg(app.theme.text_muted)),
            Span::styled(osc8_link(&mailto_url, email_addr), Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::UNDERLINED)),
        ]),
    ];

    let bio_widget = Paragraph::new(bio_text)
        .block(
            Block::default()
                .title(" [01] Systems Engineer Dossier ")
                .title_style(app.theme.title_style())
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(true)),
        )
        .wrap(Wrap { trim: true });
    f.render_widget(bio_widget, chunks[0]);

    // Right: Infrastructure Telemetry
    let telemetry_text = vec![
        Line::from(vec![
            Span::styled("ORACLE CLOUD INFRASTRUCTURE (OCI)", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• Host VM:       ", Style::default().fg(app.theme.text_muted)),
            Span::styled("Ubuntu 24.04 LTS (x86_64)", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("• Region:        ", Style::default().fg(app.theme.text_muted)),
            Span::styled("us-ashburn-1 (Ashburn, VA)", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("• Shape:         ", Style::default().fg(app.theme.text_muted)),
            Span::styled("VM.Standard.E2.1.Micro (1 OCPU, 1 GB RAM)", Style::default().fg(app.theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("SOVEREIGN SERVICE TOPOLOGY", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• Web Control:   ", Style::default().fg(app.theme.text_muted)),
            Span::styled("prateeq.in (Next.js 16 App Router on Vercel Edge)", Style::default().fg(app.theme.accent_secondary)),
        ]),
        Line::from(vec![
            Span::styled("• Cognitive Core:", Style::default().fg(app.theme.text_muted)),
            Span::styled("rag.prateeq.in (FastAPI + systemd on OCI)", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(vec![
            Span::styled("• Vector Store:  ", Style::default().fg(app.theme.text_muted)),
            Span::styled("PostgreSQL 16 + pgvector (HNSW Indexing)", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("• Local LLM:     ", Style::default().fg(app.theme.text_muted)),
            Span::styled("Ollama nomic-embed-text ($0 Token Cost)", Style::default().fg(app.theme.accent_warning)),
        ]),
        Line::from(vec![
            Span::styled("• Public SSH TUI:", Style::default().fg(app.theme.text_muted)),
            Span::styled("russh 0.45 async daemon (<25MB RSS)", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("PRESS ", Style::default().fg(app.theme.text_muted)),
            Span::styled("<2>", app.theme.badge_style(app.theme.accent_secondary)),
            Span::styled(" FOR PROJECTS  │  ", Style::default().fg(app.theme.text_muted)),
            Span::styled("<4>", app.theme.badge_style(app.theme.accent_primary)),
            Span::styled(" TO CHAT WITH AI TWIN", Style::default().fg(app.theme.text_muted)),
        ]),
    ];

    let telemetry_widget = Paragraph::new(telemetry_text)
        .block(
            Block::default()
                .title(" [02] Live Ecosystem Telemetry ")
                .title_style(app.theme.title_style())
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(false)),
        )
        .wrap(Wrap { trim: true });
    f.render_widget(telemetry_widget, chunks[1]);
}
