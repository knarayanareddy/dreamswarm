use crate::tools::synthesis::ToolSynthesisEngine;
use std::path::PathBuf;
use tokio::process::Command;

pub struct HealingManager {
    working_dir: PathBuf,
    _synthesis_engine: ToolSynthesisEngine,
}

impl HealingManager {
    pub fn new(working_dir: PathBuf, state_dir: PathBuf) -> Self {
        Self {
            working_dir: working_dir.clone(),
            _synthesis_engine: ToolSynthesisEngine::new(state_dir),
        }
    }

    /// Attempts to repair the system when a build failure or vulnerability is detected.
    ///
    /// Healing runs in a throwaway git worktree on a `heal/<timestamp>` branch.
    /// The primary working tree is never checked out, formatted, or merged, and
    /// nothing is merged into `main`. A successful heal leaves its commits on
    /// the reported branch for the operator to review and merge.
    pub async fn attempt_self_heal(&self, error_signal: &str) -> anyhow::Result<bool> {
        tracing::warn!(
            "Immune System: High-Priority Signal Triggered Self-Healing for: '{}'",
            error_signal
        );

        // Only touch a clean tree; never mix automated edits into user changes.
        let status = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&self.working_dir)
            .output()
            .await?;
        if !status.status.success() || !String::from_utf8_lossy(&status.stdout).trim().is_empty() {
            tracing::info!("Immune System: Self-healing skipped because the working tree is dirty");
            return Ok(false);
        }

        let timestamp = chrono::Utc::now().timestamp();
        let branch_name = format!("heal/{}", timestamp);
        let worktree_dir = std::env::temp_dir().join(format!("dreamswarm-heal-{}", timestamp));
        let worktree_str = worktree_dir
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Temporary directory path is not valid UTF-8"))?
            .to_string();

        let add = Command::new("git")
            .args(["worktree", "add", "-b", &branch_name, &worktree_str, "HEAD"])
            .current_dir(&self.working_dir)
            .output()
            .await?;
        if !add.status.success() {
            anyhow::bail!(
                "Immune System: Could not create healing worktree: {}",
                String::from_utf8_lossy(&add.stderr)
            );
        }

        let healed = self.heal_in_worktree(&worktree_dir).await;

        // Always remove the temporary worktree; the branch is kept on success.
        let _ = Command::new("git")
            .args(["worktree", "remove", "--force", &worktree_str])
            .current_dir(&self.working_dir)
            .output()
            .await;

        match healed {
            Ok(true) => {
                tracing::info!(
                    "Immune System: Self-healing left changes on branch '{}'. Review and merge manually.",
                    branch_name
                );
                Ok(true)
            }
            Ok(false) => {
                let _ = Command::new("git")
                    .args(["branch", "-D", &branch_name])
                    .current_dir(&self.working_dir)
                    .output()
                    .await;
                Ok(false)
            }
            Err(error) => {
                let _ = Command::new("git")
                    .args(["branch", "-D", &branch_name])
                    .current_dir(&self.working_dir)
                    .output()
                    .await;
                Err(error)
            }
        }
    }

    /// Applies baseline fixes in the disposable worktree and verifies them.
    async fn heal_in_worktree(&self, worktree: &std::path::Path) -> anyhow::Result<bool> {
        if !self.generate_automated_patch(worktree).await? {
            return Ok(false);
        }

        // No changes means there is nothing to hand back to the operator.
        let diff = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(worktree)
            .output()
            .await?;
        if !diff.status.success() || String::from_utf8_lossy(&diff.stdout).trim().is_empty() {
            tracing::info!("Immune System: Self-healing produced no changes");
            return Ok(false);
        }

        let tests_passed = self.verify_staging(worktree).await?;
        if tests_passed {
            Command::new("git")
                .args(["add", "-A"])
                .current_dir(worktree)
                .output()
                .await?;
            let commit = Command::new("git")
                .args([
                    "commit",
                    "-m",
                    "chore: automated self-healing (cargo fmt + cargo fix)",
                ])
                .current_dir(worktree)
                .output()
                .await?;
            if !commit.status.success() {
                tracing::warn!(
                    "Immune System: Could not commit healing changes: {}",
                    String::from_utf8_lossy(&commit.stderr)
                );
                return Ok(false);
            }
        }
        Ok(tests_passed)
    }

    async fn generate_automated_patch(&self, worktree: &std::path::Path) -> anyhow::Result<bool> {
        // Implementation: Apply 'cargo fmt' and 'cargo fix' as baseline immunity.
        // Failures are ignored: the verification step decides the outcome.
        Command::new("cargo")
            .args(["fmt"])
            .current_dir(worktree)
            .output()
            .await?;

        Command::new("cargo")
            .args(["fix", "--allow-dirty"])
            .current_dir(worktree)
            .output()
            .await?;

        Ok(true)
    }

    async fn verify_staging(&self, worktree: &std::path::Path) -> anyhow::Result<bool> {
        let output = Command::new("cargo")
            .args(["check"])
            .current_dir(worktree)
            .output()
            .await?;
        Ok(output.status.success())
    }
}
