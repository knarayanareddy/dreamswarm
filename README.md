<p align="center">
  <img src="docs/images/hero.png" width="400" alt="DreamSwarm Logo">
</p>

# DreamSwarm 🐝
### The Autonomous, Multi-Agent Orchestration Engine for Software Engineering
**State-of-the-Art • Self-Healing • Multi-Repo • Neural-Evolving**

[![GitHub Stars](https://img.shields.io/github/stars/knarayanareddy/dreamswarm?style=flat&color=ffd700)](https://github.com/knarayanareddy/dreamswarm/stargazers)
[![GitHub Forks](https://img.shields.io/github/forks/knarayanareddy/dreamswarm?style=flat&color=lightgrey)](https://github.com/knarayanareddy/dreamswarm/network/members)
[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-active-success.svg)](#)

---

## 📖 Overview

DreamSwarm is not just a coding assistant; it is a **persistent, autonomous hive-mind** designed to manage complex software ecosystems. Built in Rust for maximum safety and performance, DreamSwarm operates as a background daemon (KAIROS) that observes your environment, identifies engineering debt, and deploys specialized swarms to solve problems before you even notice them.

> **"DreamSwarm transforms the local developer workspace into a managed, autonomous engineering hub."**

---

## 🧭 Table of Contents
- [✨ Core Pillars](#-core-pillars)
- [🏗 Architecture](#-architecture)
- [🚀 Quick Start](#-quick-start)
- [🛠 Commands](#-commands)
- [📡 The Oracle API](#-the-oracle-api)
- [🛡 Security & Safety](#-security--safety)
- [🚧 Roadmap (14 Phases)](#-roadmap-14-phases)
- [🤝 Contributing](#-contributing)
- [📝 License](#-license)

---

## ✨ Core Pillars

### 🧠 3-Layer Memory & autoDream
DreamSwarm utilizes a revolutionary **3-layer memory architecture** that mimics biological consolidation:
- **Layer 1 (L1) - Memory Index**: High-speed, compressed pointers to core architectural facts. Always context-resident.
- **Layer 2 (L2) - Topic Files**: Granular technical details on modules, features, or bugs. Loaded JIT via vector search.
- **Layer 3 (L3) - Session Transcripts**: Raw logs of every interaction, archived for background learning.
- **autoDream Engine**: An autonomous background process that performs "Sleep Cycles" for your code—consolidating facts, pruning noise, and resolving contradictions while you sleep.

### 🕒 KAIROS Background Daemon
**Kinetic AI Real-time Operational System (KAIROS)** is the engine's heartbeat:
- **Proactive Initiative**: KAIROS monitors git activity and filesystem changes. If a bug is detected or a test is missing, it initiates a task autonomously.
- **Trust-Based Autonomy**: Operates on a dynamic trust scale. As the system proves its competence, it graduates from "Ask First" to "Autonomous Act".

### 🐝 Swarm Orchestration
Scale your output by deploying multiple specialized agents in parallel:
- **Worktree Isolation**: Agents spin up temporary git worktrees to develop features in parallel without touching your working directory.
- **Mailbox Pattern**: Asynchronous communication between agents allows for complex review loops and consensus-based decisions.

---

## 🏗 Architecture

```mermaid
graph TD
    User([User Prompt]) --> Coordinator[Swarm Coordinator]
    Coordinator -->|Delegates| Agent1[Feature Agent]
    Coordinator -->|Delegates| Agent2[Testing Agent]
    
    subgraph "Execution Plane (Mega-Workspace)"
        Agent1 -->|Tool Call| Bash[Primary Repo Worktree]
        Agent1 -->|Tool Call| Secondary[Linked Repos]
        Agent2 -->|Tool Call| Cargo[Cargo / Test Runner]
    end
    
    subgraph "Intelligence Plane"
        Bash --> Memory[(3-Layer Memory)]
        Memory <--> autoDream[autoDream Engine]
        KAIROS[KAIROS Daemon] -->|Signals| Coordinator
    end
    
    autoDream -->|Consolidates| Memory
```

---

## 🚀 Quick Start

### Installation

The minimum supported Rust version is 1.91.1. `verification.yml` has an `msrv-check` job that runs `cargo check --locked --all-features --all-targets` with 1.91.1. `ci.yml` runs the format, clippy, compile and test jobs on stable (Linux, plus macOS and Windows where listed).

```bash
# Clone the repository
git clone https://github.com/knarayanareddy/dreamswarm.git
cd dreamswarm

# Build and Install
cargo install --path .
```

### Initial Setup

```bash
# Set your provider credentials (or use --provider mock for local testing)
export ANTHROPIC_API_KEY=your_key_here

# Start the KAIROS Background Daemon
dreamswarm daemon start
```

---

## 🛠 Commands

| Command | Action |
| :--- | :--- |
| `dreamswarm chat` | Start an interactive session with the Swarm Lead. |
| `dreamswarm swarm --team NAME` | Open the swarm dashboard for a team. |
| `dreamswarm daemon run` | Run the KAIROS heart in the foreground for debugging. |
| `dreamswarm daemon status` | Show daemon status. |
| `dreamswarm api start` | Force start "The Oracle" REST API on a specific port. |

---

## 📡 The Oracle API

DreamSwarm exposes a local REST API (default port `8080`). The dashboard is served at
`http://localhost:8080/`; other clients must send the bearer token printed at startup.
The API rejects non-local Host headers and cross-origin requests. Keep the token private. After a daemon crash, a stale `~/.dreamswarm/daemon/control.json` may need to be removed manually after confirming no daemon is running.
The default in-process workers execute tasks through the agent runtime. By default they
share the project directory. To use separate workspaces, provision a distinct directory
or Git worktree for each worker and set `team_config.worker_directories` in the launch
request. Supply at least `max_workers` non-overlapping directories. Relative file and
subprocess operations use the assigned directory without changing the process-wide
directory. Changes remain in those directories and are not merged automatically.
This is not a filesystem sandbox: absolute paths, symlinks, and shell commands can
access other locations. Use OS-level isolation for untrusted work.
Non-interactive workers deny operations requiring approval unless an explicit
permission mode or rule permits them.

- **GET `/consensus`**: View a placeholder consensus response.
- **GET `/api/v1/swarm/tasks`**: Poll task status, results and failures for the active swarm.
- **GET `/api/v1/telemetry/stream`**: Real-time SSE stream of swarm activity.
- **POST `/api/v1/control/war-room`**: Initiate high-intensity stress diagnostics.
- **POST `/api/v1/control/stop`**: Stop the API-managed swarm and request the daemon to stop over an authenticated local control channel. Success acknowledges that the daemon loop stopped and coordinator cleanup returned successfully; a timeout or failure is reported as unconfirmed. On Unix, cancelling supported tool commands kills their process group. On Windows, supported commands are assigned to a kill-on-close job. Processes that escape the Unix group, or spawn and escape before Windows job assignment, may survive. External executor cleanup is not verified, and this is not an OS sandbox.

---

## 🛡 Security & Safety

DreamSwarm is built on a **Security-First** foundation:
- **5-Layer Permission Gate**: Tool execution is evaluated against Mode, Deny-lists, Allow-lists, Risk Scoring, and final User Approval. Deny rules apply in every mode, including bypass.
- **Sandboxed Consolidation**: autoDream plans memory edits in a sandbox with token and cost budgets, and only writes inside the `~/.dreamswarm/memory` directory. Self-healing runs `cargo fmt`/`cargo fix`/`cargo check` in a separate git worktree and leaves the `heal/*` branch for review; it does not merge into your branch. Neither is an OS sandbox.
- **Audit limitations**: Logs are not signed or immutable. Permission rules and shell blocklists are not an OS sandbox; run untrusted work in an isolated environment.

---

## 🚧 Roadmap (14 Phases)

DreamSwarm is evolving through 14 distinct architectural phases:

- [x] **Phase 1-4**: Core Loop, Memory, Persistence & Tool Layer.
- [x] **Phase 5**: Swarm Coordinator & Multi-Agent Logic.
- [x] **Phase 6**: "The Oracle" REST API & Dashboard.
- [x] **Phase 7-9**: Resilience, Warm-Start, and Self-Healing. Warm-start recovery is partial: the daemon writes empty checkpoints and auto-resume only logs a recent snapshot.
- [x] **Phase 10-11**: Control Signals & Multi-Repo Orchestration.
- [x] **Phase 12**: Neural Evolution & Self-Prompting.
- [ ] **Phase 13**: P2P Distributed Consensus (The HiveMind).
- [x] **Phase 14**: Predictive Conflict Resolution.

---

## 🤝 Contributing

We welcome contributions of all kinds! Whether you are implementing new tools, refining prompts, or hardening the daemon, please see our **[CONTRIBUTING.md](CONTRIBUTING.md)** for detailed dev setup and standards.

---

## 📝 License

DreamSwarm is open-source software licensed under the **Apache License, Version 2.0**.
