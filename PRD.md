# Product Requirements Document (PRD)
## Project: `prateeq-tui` (The Sovereign Rust Terminal & Public SSH Daemon)

- **Author**: Prateek Sharma (Systems Architect & Forward Deployed Engineer)
- **Target Repository**: `https://github.com/prat3010/prateeq-tui`
- **Deployment Endpoint**: `ssh prateeq.in` (Port 22/2222) & Standalone CLI (`prateeq-tui`)
- **Version**: 1.0.0-PROD
- **Status**: Approved for Construction
- **Last Updated**: 2026-11-08

---

## 1. Executive Summary & Vision

### 1.1 The Concept
`prateeq-tui` is a standalone, ultra-low-latency, memory-safe Terminal User Interface (TUI) and zero-auth public SSH daemon written from scratch in modern asynchronous Rust. 

When any developer, engineering leader, or recruiter runs:
```bash
ssh prateeq.in
```
from any terminal emulator across macOS, Linux, or Windows (without installing any local software or SSH keys), they are instantly connected to an interactive, immediate-mode terminal workspace. The application renders at 60 FPS, connects in real-time to Prateek's sovereign cloud infrastructure, and showcases his software portfolio, live systems architecture blueprints, an interactive AI Twin powered by server-sent events (SSE), and a retro cyberpunk Snake arcade game linked to a global PostgreSQL leaderboard.

### 1.2 Dual-Mode Binary
The project compiles into a single unified binary (`prateeq-tui`) capable of running in two distinct modes:
1. **Daemon Mode (`--serve` / `--port 2222`)**: An asynchronous SSH 2.0 daemon powered by `russh` and `tokio`. Accepts unlimited public guest connections into isolated, memory-safe, zero-privilege virtual terminal sessions.
2. **Local Client Mode (`--local`)**: A direct terminal client using `crossterm` and `ratatui` that runs directly on the user's local machine, complete with offline snapshot fallback for zero-network environments.

### 1.3 Engineering Prestige & Forward Deployed Engineering (FDE) Positioning
Most developer portfolios are static web templates or client-heavy React apps. `prateeq-tui` serves as undeniable empirical proof of Senior Systems Architecture and Systems Engineering mastery:
- **Zero Shell Execution**: No `/bin/sh` or `/bin/bash` processes are spawned. It is an application-only SSH server.
- **Resource Discipline**: Total server memory consumption under 25 MB RSS idle; under 1.5 MB per active guest session.
- **Deterministic Latency**: Sub-10ms frame rendering and instant keypress handling.
- **Protocol-Level Fluency**: Direct implementation of the SSH-2 transport, authentication, and channel protocol layers via pure Rust.

---

## 2. Target Personas & User Journeys

### 2.1 Primary Personas

| Persona | Motivation | Key Experience Highlight |
|---|---|---|
| **VP of Engineering / CTO** | Evaluating systems engineering depth, architectural sobriety, and production rigor. | Inspects the ASCII Systems Blueprint tab, audits resource metrics, and tests the real-time AI Twin to discuss ADRs and trade-offs. |
| **Staff / Principal Systems Engineer** | Seeking proof of systems-level craftsmanship (Rust, memory safety, concurrency, networking). | Verifies that `ssh prateeq.in` runs without spawning a POSIX shell, checks PTY resize handling, and tests edge-case ANSI escape code handling. |
| **Forward Deployed Engineering (FDE) Recruiter** | Verifying client-facing presentation, speed of delivery, and technical range. | Clicks OSC 8 terminal hyperlinks to open live case studies directly in their browser; plays the Snake game and posts to the global leaderboard. |
| **Terminal Enthusiast / Developer** | Enjoying tactile computing, Unix aesthetics, and CLI craftsmanship. | Explores vim keybindings, dynamic color themes, and custom CRT phosphor aesthetics. |

### 2.2 Key User Journeys

#### Journey A: The Instant 5-Second Impression (`ssh prateeq.in`)
1. User types `ssh prateeq.in` in their terminal.
2. Connection establishes in < 150ms. An ed25519 host key signature is exchanged. No password or user key required.
3. Ratatui initializes an alternate screen buffer, detects terminal dimensions via PTY window-size signals, and paints the Cyberpunk Noir status dashboard with real-time ping to the Oracle Cloud VPS.
4. User uses `Tab` or numbers `1-6` to navigate between views seamlessly.

#### Journey B: Conversational AI Twin Deep-Dive
1. User switches to Tab `[4] AI Twin`.
2. User types a technical question: *"Why did you choose PostgreSQL RLS over application-level multi-tenancy in Retriever?"*
3. The TUI dispatches an async HTTP streaming request to `prateeq.in/api/terminal/ai-chat`.
4. As SSE tokens arrive, the terminal displays a typewriter animation in real-time, stripping citations cleanly and auto-scrolling the viewport with smooth line wrapping.

#### Journey C: Retro Arcade & Leaderboard Glory
1. User switches to Tab `[5] Arcade`.
2. User presses `Space` to start Snake. The game loop ticks at 60 FPS with deterministic collision physics.
3. Upon collision, a Game Over dialog prompts: *"Enter your Hacker Handle:"*.
4. User types `CYBER_GUEST` and presses Enter. The score is submitted via HTTP POST to `prateeq.in/api/terminal/snake-leaderboard`.
5. The top 5 global leaderboard refreshes instantly, showing the new rank.

---

## 3. Systems Architecture

### 3.1 High-Level Component Topology

```text
               ┌────────────────────────────────────────────────────────┐
               │                     CLIENT TIER                        │
               │  Terminal Emulators: iTerm2, Alacritty, Kitty, WezTerm │
               └──────────────────────────┬─────────────────────────────┘
                                          │
                     ┌────────────────────┴────────────────────┐
                     │                                         │
              (Local Execution)                         (Remote SSH)
                     │                                         │
                     ▼                                         ▼
         ┌───────────────────────┐                 ┌───────────────────────┐
         │ Local Client Driver   │                 │ Russh SSH 2.0 Server  │
         │ - crossterm raw mode  │                 │ - Port 22/2222        │
         │ - stdin/stdout events │                 │ - Zero-auth public    │
         └───────────┬───────────┘                 │ - Session multiplexer │
                     │                             └───────────┬───────────┘
                     │                                         │
                     └────────────────────┬────────────────────┘
                                          │
                                          ▼
                     ┌─────────────────────────────────────────┐
                     │        VIRTUAL TERMINAL SESSION         │
                     │  - Ratatui Immediate-Mode Renderer      │
                     │  - App State Machine (Active Tab, Keys) │
                     │  - 60 FPS Async Game Tick Loop          │
                     └────────────────────┬────────────────────┘
                                          │
                     ┌────────────────────┴────────────────────┐
                     │                                         │
                     ▼                                         ▼
         ┌───────────────────────┐                 ┌───────────────────────┐
         │ Async HTTP / SSE Task │                 │ Static Offline Engine │
         │ - reqwest async pool  │                 │ - include_str! JSON   │
         │ - tokio mpsc channels │                 │ - Embedded Fallbacks  │
         └───────────┬───────────┘                 └───────────────────────┘
                     │
                     ▼
         ┌─────────────────────────────────────────────────────┐
         │            PRATEEK ECOSYSTEM BACKENDS               │
         │ - Next.js BFF: https://prateeq.in/api/terminal/...  │
         │ - Retriever Engine: https://rag.prateeq.in          │
         │ - Supabase pgvector & Leaderboard Ledger            │
         └─────────────────────────────────────────────────────┘
```

### 3.2 Key Dependencies & Technology Stack

| Crate | Version | Architectural Responsibility |
|---|---|---|
| `russh` | `0.44+` | Async SSH-2.0 server protocol engine. Handles SSH negotiation, cryptographic cipher suites, and channel multiplexing without C libraries (`libssh2`). |
| `russh-keys` | `0.44+` | Ed25519 & RSA host key loading, parsing, and in-memory key generation. |
| `ratatui` | `0.28+` | High-performance immediate-mode terminal UI library. Buffer-based delta rendering minimizes bytes sent over SSH. |
| `crossterm` | `0.28+` | Cross-platform terminal control (alternate screen, raw mode, mouse and key polling) for local mode. |
| `tokio` | `1.38+` | Asynchronous runtime with multi-threaded work-stealing scheduler, driving SSH connections, timer ticks, and background I/O. |
| `reqwest` | `0.12+` | Async HTTP client with connection pooling, gzip/brotli compression, and TLS via `rustls`. |
| `eventsource-stream` | `0.2+` | Parser transforming raw HTTP chunk streams into Server-Sent Events for AI Twin streaming. |
| `serde` & `serde_json` | `1.0+` | Type-safe JSON serialization/deserialization for API payloads and embedded offline fallback data. |
| `clap` | `4.5+` | Derive-based CLI flag and argument parser (`--serve`, `--port`, `--local`, `--theme`). |
| `tracing` & `tracing-subscriber` | `0.3+` | Structured telemetry, connection logging, and audit tracking. |
| `unicode-width` | `0.1+` | Accurate terminal cell width calculation for Unicode borders and CJK characters. |

---

## 4. Terminal Views & Functional Specifications

### 4.1 Global Layout Shell
Every screen adheres to a standardized 3-zone layout:
```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ [PRATEEQ-TUI] v1.0.0  ● ONLINE  (Ashburn VPS: 12ms)       2026-11-08 07:15 UTC│
│ [1] Overview  [2] Projects  [3] Architecture  [4] AI Twin  [5] Arcade  [6] Help│
├──────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│                           ACTIVE VIEWPORT CONTAINER                          │
│                                                                              │
├──────────────────────────────────────────────────────────────────────────────┤
│ <Tab/1-6> Switch Tab  │  <j/k/↑/↓> Scroll  │  <?> Help  │  <q> Quit Session  │
└──────────────────────────────────────────────────────────────────────────────┘
```

### 4.2 View 1: Overview & Systems Telemetry (`[1] Overview`)
- **Left Column: Identity & Bio Card**:
  - Name, current focus (Forward Deployed AI Systems & Enterprise RAG), location, and core philosophies (The Ponytail Principle: Deletion > Addition).
  - Social handles with OSC 8 terminal hyperlinks: GitHub, LinkedIn, Website, Email.
- **Right Column: Live Infrastructure Telemetry**:
  - Live health probe to `prateeq.in/api/analytics-summary` or `prateeq.in/api/cron/warmup`.
  - Oracle Cloud VM Specs: 1 OCPU, 1 GB RAM (or 24GB Ampere), Ubuntu 24.04 LTS, Uptime.
  - Ecosystem Status Matrix:
    - Web Control Plane (`prateeq.in`): `ACTIVE (Vercel Edge)`
    - Cognitive RAG Engine (`rag.prateeq.in`): `ACTIVE (FastAPI + pgvector)`
    - Local LLM Embeddings: `Ollama nomic-embed-text (4096-dim)`
    - Database & Storage: `Supabase PostgreSQL 16 (RLS Enforced)`

### 4.3 View 2: Projects Explorer (`[2] Projects`)
- **Split-Pane Navigation**:
  - **Left Pane (30% width)**: Scrollable list of landmark production projects:
    1. `Retriever` — Sovereign Multi-Tenant RAG Cognitive Engine
    2. `Prateek Portfolio` — Next.js 16 App Router & Sovereign Terminal
    3. `Synchronizer CMS` — Streamlit + Gemini 3.6 Flash Autonomous Sync Engine
    4. `Scoping Studio` — Project Scoping Lab & Dynamic PDF Proposal Exporter
    5. `Client Workspace` — Escrow Ledger, Razorpay Invoicing & Milestone Tracker
  - **Right Pane (70% width)**: Detailed dossier for selected project:
    - Problem Statement & Executive Summary
    - Core Architecture & Architectural Decision Records (ADRs)
    - Production Metrics (e.g., `<25ms` vector retrieval, `100%` RLS isolation)
    - Tech Stack pills rendered with stylized tags (`[Rust]`, `[FastAPI]`, `[Next.js 16]`)
    - Clickable OSC 8 hyperlinks: `[Open GitHub Repository]` and `[Launch Live Product]`.

### 4.4 View 3: Systems Architecture Blueprints (`[3] Architecture`)
- Full-screen interactive Unicode / ASCII architectural diagram illustrating Prateek's full sovereign cloud topology:
```text
  ┌─────────────────────────┐          ┌───────────────────────────────────┐
  │   Vercel Edge Network   │          │   Oracle Cloud VPS (Ubuntu 24.04) │
  │   prateeq.in (Next.js)  │          │   rag.prateeq.in (FastAPI Core)   │
  │                         │          │                                   │
  │  - App Router (React 19)│   REST   │  - Hexagonal Domain Core          │
  │  - BFF Terminal Proxy   │◄────────►│  - HNSW + BM25 Hybrid Fusion      │
  │  - Telemetry & Analytics│          │  - ColBERT MaxSim Late-Interaction│
  │  - PDF Rendering Engine │          │  - Local Ollama Embeddings        │
  └───────────┬─────────────┘          └─────────────────┬─────────────────┘
              │                                          │
              │              PostgreSQL Wire             │
              └───────────────────┬──────────────────────┘
                                  ▼
              ┌──────────────────────────────────────────┐
              │     Supabase Managed PostgreSQL 16       │
              │  - Row-Level Security (RLS) Isolation    │
              │  - pgvector 1536/768-dim Embeddings      │
              │  - Snake Arcade Global Score Ledger      │
              └──────────────────────────────────────────┘
```
- Interactive node inspector: Arrow keys allow highlighting distinct architectural nodes to inspect their latency constraints, failure modes, and security policies in a lower details pane.

### 4.5 View 4: Real-Time AI Twin Chat (`[4] AI Twin`)
- **Conversational Window**:
  - Chat history rendered as chat bubbles with distinct styling for `You` and `Prateek's AI Twin`.
  - Typewriter animation: New tokens stream incrementally as received over SSE.
  - Markdown-aware terminal renderer: Monospace code blocks, bold headings, bullet lists.
  - Citation cleaner: Automatically removes raw bracket artifacts (e.g., `[1, 2]`) to preserve clean terminal aesthetics.
- **Input Field**:
  - Multi-line text input with history buffer (Up/Down arrow recalls previous prompts).
  - Pre-populated suggested prompts on empty state:
    - `[1] "Explain your architectural rules for Retriever."`
    - `[2] "What is the Ponytail Principle in your codebase?"`
    - `[3] "How does your client escrow and scoping engine work?"`
- **Error Resilience**:
  - Connection timeout indicator after 15s with automatic retry option.
  - Visual indicator while LLM generates tokens (`⚡ Neural Thinking...`).

### 4.6 View 5: Cyberpunk Snake Arcade (`[5] Arcade`)
- **Game Engine**:
  - Fixed-size ASCII canvas (e.g., 40 columns × 20 rows).
  - Snake rendered using unicode block elements (`██`, `▓▓`, `▒▒`).
  - Food items spawn randomly with special score multipliers (`★` = 50 pts, `●` = 10 pts).
  - 60 FPS deterministic game loop running inside a dedicated `tokio::time::interval`.
- **Leaderboard Integration**:
  - Displays Top 5 Global High Scores fetched via `GET /api/terminal/snake-leaderboard`.
  - Upon death, user enters a 3 to 15 character handle.
  - Submits score to `POST /api/terminal/snake-leaderboard` asynchronously.
  - In-memory fallback if network/Supabase is unreachable so gameplay is never interrupted.

### 4.7 View 6: Help & Keybindings (`[6] Help`)
- Complete vim-friendly navigation modal:
  - `Tab` / `Shift+Tab`: Cycle active tabs.
  - `1` through `6`: Direct jump to tab.
  - `j` / `k` or `Down` / `Up`: Scroll lists and documents.
  - `Enter`: Select project or submit chat prompt.
  - `Esc`: Clear focus or return to main menu.
  - `Ctrl+C` or `q`: Graceful disconnect and terminal restoration.

---

## 5. Security Architecture & Threat Model (Zero-Trust Sandbox)

Because `prateeq-tui` exposes a public SSH daemon on the open internet, security and sandboxing are non-negotiable.

### 5.1 Threat Matrix & Mitigations

| Threat Vector | Attack Scenario | Architectural Defense |
|---|---|---|
| **Remote Code Execution (RCE)** | Attacker connects via SSH and attempts to spawn `/bin/sh`, execute bash scripts, or inject shell variables. | **Zero Process Spawning**: The SSH server completely ignores client `exec`, `shell`, or `subsystem` command requests. No POSIX process or subshell is ever invoked (`Command::new` does not exist in the codebase). All I/O maps directly to an in-memory Ratatui buffer. |
| **Denial of Service (DoS) Connection Exhaustion** | Botnet floods port 22/2222 with 10,000 concurrent TCP connections, starving server memory. | **Global & Per-IP Throttling**: Hard ceiling of 50 concurrent active SSH sessions. Per-IP token-bucket rate limiter restricts connection bursts to 5/minute. Additional connections are rejected immediately at the TCP handshake level. |
| **Idle Resource Hijacking** | Automated bot opens an SSH session and leaves it open indefinitely to consume server sockets. | **Inactivity Watchdog**: Each session tracks last input timestamp. Inactive sessions are dropped with an informational banner after 5 minutes of inactivity. |
| **Terminal Escape Injection (CSI / ANSI Bombing)** | Malicious chat or prompt payloads contain terminal control sequences attempting to alter client terminal state or dump clipboard. | **Strict Output Sanitization**: All external strings (API responses, usernames) pass through a sanitizer that strips dangerous escape codes (`CSI`, `OSC`, `DCS`) before passing into Ratatui span widgets. Only controlled Ratatui formatting is emitted. |
| **Memory Exhaustion (OOM)** | Client sends malformed SSH packets or infinite window resize requests (`SIGWINCH`) to crash the server. | **Bound Channels & Frame Limits**: SSH packet buffer capped at 32 KB. Window resize events debounced at 100ms. All Tokio MPSC channels are bounded (`buffer(32)`). |
| **Server Panic Propagation** | An unexpected boundary error in one guest's session crashes the daemon for all users. | **Panic Isolation**: Every SSH session is spawned inside `tokio::spawn` with `std::panic::AssertUnwindSafe`. Panics in a single session cleanly terminate that connection and log a structured error without bringing down the server. |

---

## 6. Data & Networking Layer

### 6.1 Backend-for-Frontend (BFF) Alignment
`prateeq-tui` leverages the existing, hardened Next.js endpoints on `prateeq.in`. This ensures zero modifications or database migration requirements on the backend:

1. **Portfolio Data**:
   - `GET https://prateeq.in/api/projects`
   - `GET https://prateeq.in/api/skills`
   - `GET https://prateeq.in/api/profile`
2. **AI Twin Streaming**:
   - `POST https://prateeq.in/api/terminal/ai-chat`
   - Payload: `{"query": "...", "history": [...], "stream": true}`
   - Headers: `Accept: text/event-stream`
3. **Knowledge Retrieval**:
   - `POST https://prateeq.in/api/terminal/query`
   - Payload: `{"query": "..."}`
4. **Arcade Leaderboard**:
   - `GET https://prateeq.in/api/terminal/snake-leaderboard`
   - `POST https://prateeq.in/api/terminal/snake-leaderboard`
   - Payload: `{"player_name": "...", "score": 120}`

### 6.2 Offline Snapshot Fallback
For local CLI runs without internet connectivity or during upstream maintenance:
- The binary bundles immutable JSON snapshots inside `assets/projects.json`, `assets/skills.json`, and `assets/profile.json` using Rust's `include_str!` macro.
- If HTTP requests fail or timeout (3s timeout limit), the app falls back seamlessly to the static snapshot and displays an `[OFFLINE CACHE]` badge in the status bar. The user experience never crashes or hangs.

---

## 7. Oracle Cloud VPS Deployment Specification

### 7.1 Infrastructure Context
- **Host**: Oracle Cloud VPS (Ubuntu 24.04 LTS, x86_64 or aarch64 Ampere).
- **Public Domain**: `prateeq.in` / `ssh.prateeq.in`.
- **Existing Services**: FastAPI (`retriever-api.service`), Ollama (`ollama.service`), Nginx reverse proxy.

### 7.2 Port Routing & Networking
To allow direct `ssh prateeq.in` without forcing users to type `-p 2222`:
1. **Management SSH**: Keep existing administrative SSH for server management on custom port `2222` or `22022`, secured by SSH key (`~/.ssh/oracle_rsa`).
2. **TUI Public SSH**: `prateeq-tui` daemon binds to `0.0.0.0:22`.
3. *Alternative (Zero-Risk Port Strategy)*:
   - `prateeq-tui` binds to `0.0.0.0:2200`.
   - Iptables redirects incoming public port 22 traffic:
     ```bash
     sudo iptables -t nat -A PREROUTING -p tcp --dport 22 -j REDIRECT --to-port 2200
     ```
   - Standard OpenSSH remains untouched on internal or fallback configurations.

### 7.3 Systemd Service Definition (`/etc/systemd/system/prateeq-tui.service`)

```ini
[Unit]
Description=Prateek Sharma Sovereign TUI & Public SSH Daemon
After=network.target
Wants=network-online.target

[Service]
Type=simple
User=prateeq-tui
Group=prateeq-tui
WorkingDirectory=/opt/prateeq-tui
ExecStart=/opt/prateeq-tui/prateeq-tui --serve --port 2200 --host 0.0.0.0
Restart=always
RestartSec=5s

# Hardened Security & Isolation
AmbientCapabilities=CAP_NET_BIND_SERVICE
CapabilityBoundingSet=CAP_NET_BIND_SERVICE
ProtectSystem=strict
ProtectHome=yes
NoNewPrivileges=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectControlGroups=yes
MemoryMax=50M
MemoryHigh=35M
LimitNOFILE=65535

# Logging
StandardOutput=journal
StandardError=journal
SyslogIdentifier=prateeq-tui

[Install]
WantedBy=multi-user.target
```

---

## 8. Step-by-Step Implementation Roadmap

```text
  ┌────────────────────────────────────────────────────────────────────────┐
  │                           MILESTONE PIPELINE                           │
  ├────────────────────────────────────────────────────────────────────────┤
  │ [M1] Project Scaffolding & Cargo Setup (Completed in this phase)       │
  │      - Cargo.toml, workspace setup, project skeleton, static assets    │
  │                                                                        │
  │ [M2] Core Ratatui Application & Views                                  │
  │      - App state machine, tabs, header/footer, offline data renderer   │
  │                                                                        │
  │ [M3] Async HTTP Layer & AI Twin SSE Streaming                          │
  │      - reqwest client, SSE parser, typewriter buffer, citation cleaner │
  │                                                                        │
  │ [M4] Cyberpunk Snake Game Engine & Supabase Leaderboard                │
  │      - 60fps tick loop, collision grid, score submission flow          │
  │                                                                        │
  │ [M5] Russh Async SSH Daemon & PTY Session Multiplexer                  │
  │      - Zero-auth public handshake, SIGWINCH handling, panic sandbox    │
  │                                                                        │
  │ [M6] Production VPS Deployment, Systemd & Cross-Compilation            │
  │      - x86_64 Linux release build, systemd service, port forwarding    │
  └────────────────────────────────────────────────────────────────────────┘
```

### Milestone Breakdown

- **Milestone 1: Project Scaffolding & Cargo Setup (CURRENT)**
  - Initialize `/Users/prateeksharma/Developer/prateeq-tui`
  - Draft exhaustive `PRD.md`
  - Configure `Cargo.toml` with dependencies (`ratatui`, `russh`, `tokio`, `crossterm`, `reqwest`, `serde`)
  - Create directory layout, baseline `.gitignore`, and `README.md`
  - Add offline snapshot JSON files in `assets/`
  - Provide skeleton modules in `src/` (`main.rs`, `app.rs`, `config.rs`, `ui/`, `ssh/`, `api/`, `game/`)

- **Milestone 2: Core TUI Rendering & Navigation**
  - Implement Ratatui widgets for Overview, Projects (with OSC 8 links), Architecture ASCII map, and Help modal.
  - Implement full keyboard navigation (`Tab`, `1-6`, `j/k`, `q`, `?`).

- **Milestone 3: Live Networking & AI Twin Streaming**
  - Wire `reqwest` async calls to `https://prateeq.in/api/projects` and `api/profile`.
  - Connect SSE stream to `https://prateeq.in/api/terminal/ai-chat` with real-time typewriter effect.

- **Milestone 4: Snake Arcade Engine & Leaderboard**
  - Build the 60fps game loop, food generation, and collision detection.
  - Wire score submission and leaderboard retrieval to `https://prateeq.in/api/terminal/snake-leaderboard`.

- **Milestone 5: Russh SSH 2.0 Daemon Integration**
  - Implement `russh::server::Server` and `russh::server::Handler`.
  - Handle PTY window resizing, zero-auth public guest entry, connection throttling, and panic containment.

- **Milestone 6: VPS Deployment & Automation**
  - Cross-compile binary for `x86_64-unknown-linux-gnu`.
  - Install systemd service unit on Oracle Cloud VPS.
  - Configure port 22/2200 NAT forwarding and verify live connection with `ssh prateeq.in`.

---

## 9. Success Metrics & Verification Gates

1. **Cold Start Latency**: < 200ms from SSH connection initiation to initial Ratatui frame paint.
2. **Memory Footprint**: Daemon idle resident memory < 25 MB RSS on Linux; each active guest session adds < 1.5 MB.
3. **Security Assurance**: Zero arbitrary shell access. `ssh prateeq.in /bin/bash` or `cat /etc/passwd` rejected immediately without execution.
4. **Resilience**: Upstream Next.js or Supabase downtime causes zero crashes; TUI automatically falls back to offline snapshots with clear UI warning pills.
5. **Aesthetic Polish**: Flawless visual contrast, 60fps gameplay, and responsive resizing down to 80×24 terminal dimensions.
