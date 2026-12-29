use dreamswarm::db::Database;
use dreamswarm::query::engine::QueryEngine;
use dreamswarm::runtime::agent_loop::AgentRuntime;
use dreamswarm::runtime::config::{AppConfig, DeepSeekConfig};
use dreamswarm::runtime::permissions::{AgentMode, Permission, PermissionGate, RiskLevel};
use dreamswarm::runtime::session::{ContentBlock, MessageContent, Session};
use dreamswarm::swarm::mailbox::Mailbox;
use dreamswarm::tools::{bash_tool::BashTool, file_write::FileWriteTool, Tool, ToolRegistry};
use serde_json::json;

#[test]
fn bypass_mode_still_enforces_deny_rules() {
    let gate = PermissionGate::new(AgentMode::BypassPermissions, &[], &["Bash(rm*)".into()]);
    assert!(matches!(
        gate.check("Bash", RiskLevel::Dangerous, "rm -rf /tmp/x"),
        Permission::Deny(_)
    ));
    let open = PermissionGate::new(AgentMode::BypassPermissions, &[], &[]);
    assert_eq!(
        open.check("Bash", RiskLevel::Dangerous, "rm -rf /tmp/x"),
        Permission::Allow
    );
}

#[test]
fn telemetry_history_and_session_prefix_queries() {
    let tmp = tempfile::tempdir().unwrap();
    let db = Database::new(&tmp.path().to_path_buf()).unwrap();
    db.migrate().unwrap();
    db.log_telemetry_event("swarm", "launch", &json!({"workers": 2}))
        .unwrap();
    let all = db.get_telemetry_history(None, 10).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0]["event_type"], "launch");
    assert_eq!(
        db.get_telemetry_history(Some("swarm"), 10).unwrap().len(),
        1
    );
    assert_eq!(
        db.get_telemetry_history(Some("other"), 10).unwrap().len(),
        0
    );

    let session = Session::new();
    db.save_session(&session).unwrap();
    let loaded = db.load_session(&session.id[..8]).unwrap();
    assert_eq!(loaded.id, session.id);
    // '%' must be treated literally, not as a wildcard.
    assert!(db.load_session("%").is_err());
}

#[test]
fn mailbox_receive_skips_corrupt_lines_without_losing_them() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().to_path_buf();
    let mut receiver = Mailbox::new(base.clone(), "team1", "worker1").unwrap();
    let sender = Mailbox::new(base.clone(), "team1", "lead").unwrap();
    let inbox = base
        .join("teams")
        .join("team1")
        .join("inboxes")
        .join("worker1.jsonl");
    std::fs::write(&inbox, "not json\n").unwrap();
    sender.send_chat("worker1", "hello").unwrap();
    let unread = receiver.receive().unwrap();
    assert_eq!(unread.len(), 1);
    let contents = std::fs::read_to_string(&inbox).unwrap();
    assert!(contents.contains("not json"));
    assert!(receiver.receive().unwrap().is_empty());
}

#[test]
fn real_signatures_do_not_allow_shell_chains_or_env_writes() {
    let config = AppConfig::default();
    let gate = PermissionGate::new(
        AgentMode::Default,
        &config.allow_patterns,
        &config.deny_patterns,
    );
    let bash = BashTool;
    let signature = bash.command_signature(&json!({"command": "ls; touch /tmp/unwanted"}));
    assert_eq!(
        gate.check("Bash", RiskLevel::Dangerous, &signature),
        Permission::Ask
    );
    assert_eq!(
        gate.check(
            "Bash",
            RiskLevel::Dangerous,
            &bash.command_signature(&json!({"command":"cargo test"}))
        ),
        Permission::Allow
    );
    let write = FileWriteTool;
    for path in [".env", "./.env.local", "/tmp/project/.env"] {
        let sig = write.command_signature(&json!({"path": path}));
        assert!(matches!(
            gate.check("FileWrite", RiskLevel::Moderate, &sig),
            Permission::Deny(_)
        ));
    }
}

#[test]
fn permission_modes_and_pattern_literals() {
    assert!("invalid".parse::<AgentMode>().is_err());
    assert_eq!(
        "bypass-permissions".parse::<AgentMode>().unwrap(),
        AgentMode::BypassPermissions
    );
    for mode in [AgentMode::ReadOnly, AgentMode::Plan] {
        let gate = PermissionGate::new(mode, &[], &[]);
        assert!(matches!(
            gate.check("Bash", RiskLevel::Dangerous, "ls"),
            Permission::Deny(_)
        ));
    }
    let gate = PermissionGate::new(AgentMode::AcceptEdits, &[], &["FileWrite(.env*)".into()]);
    assert!(matches!(
        gate.check("FileWrite", RiskLevel::Moderate, ".env"),
        Permission::Deny(_)
    ));
    assert_eq!(
        gate.check("FileWrite", RiskLevel::Moderate, "xenv"),
        Permission::Allow
    );
}

#[test]
fn config_roundtrip_does_not_save_secrets() {
    let tmp = tempfile::tempdir().unwrap();
    let config = AppConfig {
        state_dir: tmp.path().to_path_buf(),
        model: "test-model".into(),
        deepseek_config: Some(DeepSeekConfig {
            api_key: "super-secret".into(),
            model: "deepseek".into(),
        }),
        ..Default::default()
    };
    config.save_to_toml().unwrap();
    let contents = std::fs::read_to_string(tmp.path().join("config.toml")).unwrap();
    assert!(!contents.contains("super-secret"));
    assert!(!serde_json::to_string(&config)
        .unwrap()
        .contains("super-secret"));
    let loaded = AppConfig::load_from_toml(tmp.path());
    assert_eq!(loaded.model, "test-model");
    assert!(loaded.deepseek_config.unwrap().api_key.is_empty());
}

#[tokio::test]
async fn tool_use_is_preserved_before_result() {
    let tmp = tempfile::tempdir().unwrap();
    let config = AppConfig {
        state_dir: tmp.path().to_path_buf(),
        ..Default::default()
    };
    let db = Database::new(&config.state_dir).unwrap();
    db.migrate().unwrap();
    let engine = QueryEngine::new("mock", &config.model, &config).unwrap();
    let mut tools = ToolRegistry::new();
    tools.register(Box::new(BashTool));
    let mut agent = AgentRuntime::new(Session::new(), engine, tools, config, db, None);
    agent
        .run_turn("run command", |_, _| async { false })
        .await
        .unwrap();
    assert!(
        matches!(&agent.session.messages[1].content, MessageContent::Mixed(blocks) if matches!(&blocks[0], ContentBlock::ToolUse { .. }))
    );
    assert!(
        matches!(&agent.session.messages[2].content, MessageContent::Mixed(blocks) if matches!(&blocks[0], ContentBlock::ToolResult { is_error: true, .. }))
    );
}
