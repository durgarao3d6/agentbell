use agentbell_adapters::install_plan::{InstallPlan, PlanError, Target, MAX_CONFIG_BYTES};
use serde_json::{json, Value};

const INSTANCE: &str = "0123456789abcdef0123456789abcdef";
const EXE: &str = "C:/AgentBell/agentbell-hook.exe";

#[test]
fn codex_preserves_other_hooks_and_repeated_install_is_byte_identical() {
    let original = br#"{ "description":"personal", "other": {"enabled": true}, "hooks": {"Stop":[{"hooks":[{"type":"command","command":"existing"}]}], "PreToolUse":[]}}"#;
    let plan = InstallPlan::new(Some(original), Target::CodexCli, INSTANCE, EXE).unwrap();
    assert!(plan.changes());
    assert!(plan.original() == Some(original.as_slice()));
    assert!(plan.apply_to(Some(original)).unwrap() == plan.preview());
    let output: Value = serde_json::from_slice(plan.preview()).unwrap();
    assert_eq!(output["description"], "personal");
    assert_eq!(output["other"], json!({"enabled": true}));
    assert_eq!(
        output["hooks"]["Stop"][0]["hooks"][0]["command"],
        "existing"
    );
    assert_eq!(output["hooks"]["Stop"].as_array().unwrap().len(), 2);
    assert_eq!(output["hooks"]["PreToolUse"], json!([]));
    for event in Target::CodexCli.hooks() {
        let group = output["hooks"][event].as_array().unwrap().last().unwrap();
        assert_eq!(
            group["hooks"][0]["command"],
            format!("{EXE} codex-cli {event} {INSTANCE}")
        );
        assert_eq!(group["hooks"][0]["timeout"], 3);
    }
    let again = InstallPlan::new(Some(plan.preview()), Target::CodexCli, INSTANCE, EXE).unwrap();
    assert!(!again.changes());
    assert!(again.preview() == plan.preview());
    assert!(plan.rollback(Some(plan.preview())).unwrap() == Some(original.as_slice()));
    assert!(again.rollback(Some(again.preview())).unwrap() == Some(plan.preview()));
}

#[test]
fn antigravity_uses_named_definitions_and_preserves_unrelated_settings() {
    for (target, name) in [
        (Target::AntigravityCli, "antigravity-cli"),
        (Target::AntigravityDesktop, "antigravity-desktop"),
    ] {
        let original = br#"{"my-hook":{"enabled":false,"PreToolUse":[]}}"#;
        let plan = InstallPlan::new(Some(original), target, INSTANCE, EXE).unwrap();
        let output: Value = serde_json::from_slice(plan.preview()).unwrap();
        assert_eq!(output["my-hook"], json!({"enabled":false,"PreToolUse":[]}));
        let definition = &output[format!("agentbell-{name}-{INSTANCE}")];
        assert!(definition.get("PostInvocation").is_none());
        for event in target.hooks() {
            assert_eq!(
                definition[event][0]["command"],
                format!("{EXE} {name} {event} {INSTANCE}")
            );
        }
        assert!(
            !InstallPlan::new(Some(plan.preview()), target, INSTANCE, EXE)
                .unwrap()
                .changes()
        );
        assert!(plan.rollback(Some(plan.preview())).unwrap() == Some(original.as_slice()));
    }
}

#[test]
fn stale_install_and_rollback_never_replace_later_edits() {
    let plan = InstallPlan::new(None, Target::CodexCli, INSTANCE, EXE).unwrap();
    assert!(plan.original().is_none());
    assert!(plan.rollback(Some(plan.preview())).unwrap().is_none());
    assert_eq!(plan.apply_to(Some(b"{}")), Err(PlanError::StaleConfig));
    assert_eq!(plan.rollback(Some(b"{}")), Err(PlanError::StaleConfig));
    assert_eq!(plan.rollback(None), Err(PlanError::StaleConfig));
    let mut reformatted = plan.preview().to_vec();
    reformatted.push(b' ');
    assert_eq!(
        plan.rollback(Some(&reformatted)),
        Err(PlanError::StaleConfig)
    );
}

#[test]
fn edited_managed_entries_and_duplicate_registrations_are_conflicts() {
    for target in [Target::CodexCli, Target::AntigravityCli] {
        let plan = InstallPlan::new(None, target, INSTANCE, EXE).unwrap();
        let mut output: Value = serde_json::from_slice(plan.preview()).unwrap();
        match target {
            Target::CodexCli => output["hooks"]["Stop"][0]["hooks"][0]["timeout"] = json!(30),
            _ => output[format!("agentbell-antigravity-cli-{INSTANCE}")]["enabled"] = json!(false),
        }
        let bytes = serde_json::to_vec(&output).unwrap();
        assert!(matches!(
            InstallPlan::new(Some(&bytes), target, INSTANCE, EXE),
            Err(PlanError::Conflict)
        ));
    }
    let plan = InstallPlan::new(None, Target::CodexCli, INSTANCE, EXE).unwrap();
    let mut output: Value = serde_json::from_slice(plan.preview()).unwrap();
    let duplicate = output["hooks"]["Stop"][0].clone();
    output["hooks"]["Stop"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(matches!(
        InstallPlan::new(
            Some(&serde_json::to_vec(&output).unwrap()),
            Target::CodexCli,
            INSTANCE,
            EXE
        ),
        Err(PlanError::Conflict)
    ));
}

#[test]
fn rejects_ambiguous_malformed_oversized_and_unknown_shapes() {
    for bytes in [
        b"{".as_slice(),
        b"",
        br#"{"x":1,"x":2}"#,
        br#"{"other":{"x":1,"x":2}}"#,
    ] {
        assert!(matches!(
            InstallPlan::new(Some(bytes), Target::CodexCli, INSTANCE, EXE),
            Err(PlanError::InvalidJson)
        ));
    }
    for bytes in [
        b"[]".as_slice(),
        b"null",
        br#"{"hooks":null}"#,
        br#"{"hooks":{"Stop":{}}}"#,
        br#"{"hooks":{"Stop":[null]}}"#,
    ] {
        assert!(matches!(
            InstallPlan::new(Some(bytes), Target::CodexCli, INSTANCE, EXE),
            Err(PlanError::InvalidShape)
        ));
    }
    let deep = format!("{}0{}", "[".repeat(200), "]".repeat(200));
    assert!(matches!(
        InstallPlan::new(Some(deep.as_bytes()), Target::CodexCli, INSTANCE, EXE),
        Err(PlanError::InvalidJson)
    ));
    assert!(matches!(
        InstallPlan::new(
            Some(&vec![b' '; MAX_CONFIG_BYTES + 1]),
            Target::CodexCli,
            INSTANCE,
            EXE
        ),
        Err(PlanError::Oversized)
    ));
}

#[test]
fn commands_reject_shell_expansion_relative_paths_and_other_executables() {
    for path in [
        "agentbell-hook.exe",
        "C:agentbell-hook.exe",
        "//server/share/agentbell-hook.exe",
        "C:/Agent Bell/agentbell-hook.exe",
        "C:/a&b/agentbell-hook.exe",
        "C:/%USER%/agentbell-hook.exe",
        "C:/$HOME/agentbell-hook.exe",
        "C:/../agentbell-hook.exe",
        "C:/CON/agentbell-hook.exe",
        "C:/AgentBell/other.exe",
        "C:/AgentBell/agentbell-hook.exe\n",
    ] {
        assert!(matches!(
            InstallPlan::new(None, Target::CodexCli, INSTANCE, path),
            Err(PlanError::UnsupportedExecutablePath)
        ));
    }
    assert!(InstallPlan::new(
        None,
        Target::CodexCli,
        INSTANCE,
        r"C:\AgentBell\agentbell-hook.exe"
    )
    .is_ok());
    assert!(InstallPlan::new(
        None,
        Target::CodexCli,
        INSTANCE,
        "C:/Users/RUNNER~1/AppData/Local/Temp/agentbell-hook.exe"
    )
    .is_ok());
    assert!(matches!(
        InstallPlan::new(None, Target::CodexCli, "bad", EXE),
        Err(PlanError::InvalidInstance)
    ));
}

#[test]
fn unrelated_numbers_and_hook_groups_retain_exact_json_tokens() {
    let unrelated = r#"{ "precise": 0.12345678901234567890123456789, "large": 18446744073709551616123, "negative_zero": -0, "escaped": "\u0061" }"#;
    let group = r#"{ "hooks": [{"type":"command","command":"existing","custom":1.2345678901234567890123456789}] }"#;
    for target in [
        Target::CodexCli,
        Target::AntigravityCli,
        Target::AntigravityDesktop,
    ] {
        let original = format!(r#"{{"unrelated":{unrelated},"hooks":{{"Stop":[{group}]}}}}"#);
        let plan = InstallPlan::new(Some(original.as_bytes()), target, INSTANCE, EXE).unwrap();
        let preview = std::str::from_utf8(plan.preview()).unwrap();
        assert!(preview.contains(unrelated));
        assert!(preview.contains(group));
        assert!(plan.rollback(Some(plan.preview())).unwrap() == Some(original.as_bytes()));
        assert!(
            !InstallPlan::new(Some(plan.preview()), target, INSTANCE, EXE)
                .unwrap()
                .changes()
        );
    }
}
