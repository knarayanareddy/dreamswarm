# Security Policy

## 🛡️ Reporting Vulnerabilities
**DO NOT open a public issue for security vulnerabilities.**

Instead, report them. Use GitHub Security Advisories: [Report a vulnerability](https://github.com/knarayanareddy/dreamswarm/security/advisories/new). The maintainers are reachable through the repository.

### What to Include
- Description of the vulnerability.
- Steps to reproduce.
- Potential impact.
- Suggested fix (if you have one).

### What to Expect
- **Acknowledgment**: Within 24 hours.
- **Assessment**: Within 72 hours.
- **Fix Timeline**: Critical — 7 days. High — 14 days. Medium — 30 days.
- **Credit**: You will be credited in the advisory (unless you prefer anonymity).

---

## 🏗️ Security Architecture
DreamSwarm has four trust boundaries. Changes to any of these require extra security review:

### 1. Permission System (`runtime/permissions.rs`)
The 5-layer permission model gates all tool execution. Changes here can expose users to unsafe operations.
**High-risk areas**: Bash command validators, permission escalation logic, and allow/deny pattern matching.

### 2. Mailbox Pattern (`swarm/mailbox.rs`)
Workers communicate with the coordinator through file-based mailboxes. Changes here can allow workers to bypass approval requirements.

### 3. Trust Degradation (`daemon/trust.rs`)
The daemon's trust system controls autonomous action. Changes here can allow the daemon to act beyond its trust level.

### 4. autoDream Sandbox (`dream/sandbox.rs`)
Memory consolidation runs in a restricted sandbox. Changes here can allow memory consolidation to corrupt source files or execute arbitrary commands. It is a budget and operation gate, not an OS sandbox; topic paths are checked to stay inside the memory directory.

### 5. Self-Healing (`daemon/healing.rs`)
Self-healing runs `cargo fmt`, `cargo fix` and `cargo check` in a separate git worktree and skips when the working tree is dirty. It leaves the `heal/*` branch for review and never merges to your branch. Changes here can make the daemon modify your repository.

---

## 🧪 Known Attack Surfaces

### DREAMSWARM.md Injection
A malicious `DREAMSWARM.md` in a cloned repository could contain prompt injection instructions.
**Mitigation**: Display a warning when `DREAMSWARM.md` is loaded from an untrusted repo. Never auto-execute instructions without confirmation.

### Bash Command Injection
Bash tool validators can potentially be bypassed by creative command construction.
**Mitigation**: a regex blocklist of ~25 dangerous patterns, plus the permission gate's deny list and a guard that blocks allow-list rules for shell syntax (pipes, redirects, command substitution). Blocklists are not an OS sandbox — run untrusted work in an isolated environment.

### Memory Poisoning
Malicious content stored in memory could influence future agent behavior.
**Mitigation**: Skeptical memory principle—the agent verifies memory against the codebase before acting.

---

## 📦 Dependency Policy
- All dependencies are audited via `cargo-deny` and `cargo-audit` (`deny.toml` lists two documented advisory ignores).
- No `unsafe` code without explicit justification.
- Network access is limited to the configured model provider endpoint and the optional S3 relay.
- Tools resolve relative paths inside the working directory (or a per-worker directory), but absolute paths, symlinks and shell commands can reach other locations. This is not a filesystem sandbox.
