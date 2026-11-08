//! Systems Architecture Blueprint View (Unicode / ASCII Topology Map).

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::app::App;

pub fn render_architecture(f: &mut Frame, app: &App, area: Rect) {
    let blueprint_lines = vec![
        Line::from(vec![
            Span::styled("SOVEREIGN SYSTEMS ARCHITECTURE — MULTI-TIER RESILIENT TOPOLOGY", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("   ┌─────────────────────────────────────────┐", Style::default().fg(app.theme.accent_secondary)),
            Span::styled("            ┌────────────────────────────────────────┐", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(vec![
            Span::styled("   │          VERCEL EDGE NETWORK            │", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::styled("            │    ORACLE CLOUD VPS (Ubuntu 24.04)     │", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("   │   prateeq.in (Next.js 16 App Router)    │", Style::default().fg(app.theme.accent_secondary)),
            Span::styled("            │      rag.prateeq.in (FastAPI Engine)   │", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(vec![
            Span::styled("   ├─────────────────────────────────────────┤", Style::default().fg(app.theme.accent_secondary)),
            Span::styled("            ├────────────────────────────────────────┤", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(vec![
            Span::styled("   │ • React 19 Server Components            │", Style::default().fg(app.theme.text)),
            Span::styled("            │ • Hexagonal Clean Domain Architecture  │", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("   │ • BFF Gateway & Telemetry Proxy         │", Style::default().fg(app.theme.text)),
            Span::styled("   HTTPS    │ • HNSW Vector Indexing (<25ms)         │", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("   │ • Lenis Smooth Scroll Isolation         │", Style::default().fg(app.theme.text)),
            Span::styled("◄──────────►│ • BM25 Reciprocal Rank Fusion (RRF)    │", Style::default().fg(app.theme.accent_warning)),
        ]),
        Line::from(vec![
            Span::styled("   │ • ADR-05 Portal Containment System      │", Style::default().fg(app.theme.text)),
            Span::styled("            │ • Local Ollama Embeddings (nomic-embed)│", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("   └────────────────────┬────────────────────┘", Style::default().fg(app.theme.accent_secondary)),
            Span::styled("            └────────────────────┬───────────────────┘", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(vec![
            Span::styled("                        │                                                │", Style::default().fg(app.theme.border)),
        ]),
        Line::from(vec![
            Span::styled("                        │             PostgreSQL Protocol Wire           │", Style::default().fg(app.theme.text_muted)),
        ]),
        Line::from(vec![
            Span::styled("                        └───────────────────────┬────────────────────────┘", Style::default().fg(app.theme.border)),
        ]),
        Line::from(vec![
            Span::styled("                                                ▼", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(vec![
            Span::styled("                               ┌──────────────────────────────────┐", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(vec![
            Span::styled("                               │   SUPABASE POSTGRESQL 16 CLOUD   │", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("                               ├──────────────────────────────────┤", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(vec![
            Span::styled("                               │ • Strict Row-Level Security (RLS)│", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("                               │ • pgvector 1536 / 768-dim Store  │", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("                               │ • Snake Leaderboard Global Ledger│", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("                               │ • Client Escrow & Audit Logs     │", Style::default().fg(app.theme.text)),
        ]),
        Line::from(vec![
            Span::styled("                               └──────────────────────────────────┘", Style::default().fg(app.theme.accent_primary)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("ARCHITECTURAL GOVERNANCE RULES:", Style::default().fg(app.theme.text).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("1. Ponytail Principle: ", Style::default().fg(app.theme.accent_primary).add_modifier(Modifier::BOLD)),
            Span::raw("Zero unnecessary layers. Deletion preferred over speculative abstractions."),
        ]),
        Line::from(vec![
            Span::styled("2. Multi-Tenancy Isolation: ", Style::default().fg(app.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::raw("Tenant vector data strictly scoped at the database RLS level, never in memory."),
        ]),
        Line::from(vec![
            Span::styled("3. Production Truth: ", Style::default().fg(app.theme.accent_warning).add_modifier(Modifier::BOLD)),
            Span::raw("All data feeds from authentic microservices. Zero mock toys or synthetic simulations."),
        ]),
    ];

    let widget = Paragraph::new(blueprint_lines)
        .block(
            Block::default()
                .title(" [03] Cloud Systems Architecture & ADR Topology ")
                .title_style(app.theme.title_style())
                .borders(Borders::ALL)
                .border_style(app.theme.border_style(true)),
        );
    f.render_widget(widget, area);
}
