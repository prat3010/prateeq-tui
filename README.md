# `prateeq-tui` ⚡🖥️

> **The Sovereign Rust TUI & Public SSH Daemon (`ssh prateeq.in`)**  
> An immediate-mode terminal workspace built with `ratatui` + `russh` + `tokio`, connecting directly to live sovereign AI cloud systems.

[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![SSH](https://img.shields.io/badge/SSH-russh_0.45-blue?logo=gnubash)](https://github.com/warp-tech/russh)
[![TUI](https://img.shields.io/badge/TUI-ratatui_0.28-green)](https://ratatui.rs)
[![License](https://img.shields.io/badge/License-MIT-purple)](LICENSE)

---

## 🌟 The Experience

Connect instantly from any terminal worldwide without installing anything:
```bash
ssh prateeq.in
```

Or run locally on your workstation:
```bash
cargo run --release -- --local
```

---

## 🏗️ What is `prateeq-tui`?

`prateeq-tui` is a dual-mode asynchronous Rust application:
1. **Public SSH 2.0 Daemon (`--serve`)**: A zero-auth, zero-privilege SSH server powered by `russh`. Spawns isolated virtual terminal sessions without spawning `/bin/sh` or any subshells. It runs with strict memory bounds (< 25MB baseline RSS).
2. **Local Workstation TUI (`--local`)**: A high-performance direct terminal client using `crossterm` and `ratatui` with embedded offline JSON fallback.

---

## 🖥️ Terminal Views

| Tab | Name | Description |
|---|---|---|
| `[1]` | **Overview** | Identity card, engineering philosophy (Ponytail Principle: Deletion > Addition), and live telemetry probes to the Oracle Cloud VPS and Vercel edge network. |
| `[2]` | **Projects** | Split-pane interactive portfolio explorer with case studies, architectural decision records (ADRs), and clickable **OSC 8 terminal hyperlinks**. |
| `[3]` | **Architecture** | Full-screen Unicode/ASCII architectural blueprint illustrating the sovereign cloud stack (Vercel BFF, Oracle Cloud FastAPI, pgvector, and local Ollama). |
| `[4]` | **AI Twin** | Real-time conversational AI Twin streaming responses token-by-token over Server-Sent Events (SSE) from `rag.prateeq.in`. |
| `[5]` | **Arcade** | 60 FPS Cyberpunk Snake game with collision physics and global PostgreSQL leaderboard syncing to `prateeq.in`. |
| `[6]` | **Help** | Navigation cheat sheet and keybindings guide. |

---

## ⌨️ Keybindings

- **`Tab` / `Shift+Tab`**: Cycle through tabs
- **`1` - `6`**: Jump directly to Tab 1–6
- **`j` / `k`** or **`↓` / `↑`**: Scroll lists and documents
- **`Space`**: Start / Pause Snake arcade game
- **`Enter`**: Submit AI Twin chat prompt / select item
- **`?`**: Toggle Help modal
- **`q`** or **`Ctrl+C`**: Quit / disconnect session

---

## 🔒 Security Architecture (Zero-Trust Sandbox)

- **Zero Shell Execution**: No subshells (`/bin/sh`, `/bin/bash`, `cmd.exe`) are ever spawned. Channels are wired directly to Ratatui's in-memory render buffer.
- **Strict Concurrency Limits**: Capped at 50 concurrent SSH connections globally with per-IP rate limiting (5 connections/min).
- **Inactivity Dropper**: Sessions automatically drop after 5 minutes of idle time.
- **Output Sanitization**: External strings and user input are stripped of terminal control sequences (CSI/DCS/OSC) before rendering.
- **Panic Containment**: Every SSH session runs inside an isolated task wrapped with `catch_unwind`. A panic in one session never affects other users or the daemon.

---

## 🚀 Quickstart & Development

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) (1.78+ recommended)

### Build & Run Locally
```bash
# Clone the repository
git clone https://github.com/prat3010/prateeq-tui.git
cd prateeq-tui

# Run local TUI mode
cargo run -- --local

# Run in SSH Daemon mode on port 2222
cargo run -- --serve --port 2222
```

In another terminal, connect to your local daemon:
```bash
ssh -p 2222 guest@localhost
```

---

## 📦 Deployment Specification (Oracle Cloud VPS)

The daemon runs on Ubuntu 24.04 LTS managed via systemd:
- **Service**: `/etc/systemd/system/prateeq-tui.service`
- **Memory Ceiling**: `MemoryMax=50M`
- **Port Forwarding**: Public port 22 forwarded via iptables to daemon internal port 2200.

For full architectural specifications, see [`PRD.md`](PRD.md).

---

## 📜 License
MIT © Prateek Sharma
