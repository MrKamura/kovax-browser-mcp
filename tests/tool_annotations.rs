//! Every MCP tool publishes the four boolean hints OpenAI's directory requires.

use kovax_mcp::{KovaxServer, PolicyConfig};
use rmcp::ServerHandler;

fn assert_hints(
    name: &str,
    read_only: bool,
    destructive: bool,
    idempotent: bool,
    open_world: bool,
) {
    let server = KovaxServer::new(PolicyConfig::default());
    let tool = server
        .get_tool(name)
        .unwrap_or_else(|| panic!("missing tool {name}"));
    let annotations = tool
        .annotations
        .clone()
        .unwrap_or_else(|| panic!("{name} has no annotations"));
    let wire = serde_json::to_value(&annotations).expect("annotations serialize");
    for key in [
        "readOnlyHint",
        "destructiveHint",
        "idempotentHint",
        "openWorldHint",
    ] {
        assert!(
            wire.get(key).is_some_and(|value| value.is_boolean()),
            "{name} {key} must be an explicit boolean, got {wire}"
        );
    }
    assert_eq!(
        annotations.read_only_hint,
        Some(read_only),
        "{name} readOnlyHint"
    );
    assert_eq!(
        annotations.destructive_hint,
        Some(destructive),
        "{name} destructiveHint"
    );
    assert_eq!(
        annotations.idempotent_hint,
        Some(idempotent),
        "{name} idempotentHint"
    );
    assert_eq!(
        annotations.open_world_hint,
        Some(open_world),
        "{name} openWorldHint"
    );
}

#[test]
fn session_new_hints() {
    assert_hints("session_new", false, false, false, false);
}

#[test]
fn session_list_hints() {
    assert_hints("session_list", true, false, true, false);
}

#[test]
fn session_close_hints() {
    assert_hints("session_close", false, true, true, false);
}

#[test]
fn goto_hints() {
    assert_hints("goto", false, false, false, true);
}

#[test]
fn snapshot_hints() {
    assert_hints("snapshot", true, false, true, false);
}

#[test]
fn markdown_hints() {
    assert_hints("markdown", true, false, true, false);
}

#[test]
fn click_hints() {
    assert_hints("click", false, true, false, true);
}

#[test]
fn fill_hints() {
    assert_hints("fill", false, false, true, false);
}

#[test]
fn tabs_hints() {
    assert_hints("tabs", true, false, true, false);
}

#[test]
fn tab_focus_hints() {
    assert_hints("tab_focus", false, false, true, false);
}

#[test]
fn screenshot_hints() {
    assert_hints("screenshot", true, false, true, false);
}

#[test]
fn extract_list_hints() {
    assert_hints("extract_list", true, false, true, false);
}

#[test]
fn extract_hints() {
    assert_hints("extract", false, true, false, true);
}

#[test]
fn status_hints() {
    assert_hints("status", true, false, true, false);
}
