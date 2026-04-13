//! Integration tests that verify the parser can successfully parse all fixture files.
//!
//! Each test loads a real `.chat.md` file from `tests/fixtures/` and asserts that
//! the parser produces a valid AST with expected structural properties.

use std::fs;
use std::path::Path;

use view_session::ast::Section;
use view_session::parser;
use view_session::renderer;

fn parse_fixture(name: &str) -> view_session::ast::ChatLog {
    let path = Path::new("tests/fixtures").join(name);
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read fixture {}: {}", name, e));
    parser::parse(&content)
        .unwrap_or_else(|e| panic!("Failed to parse fixture {}: {}", name, e))
}

fn count_sections(log: &view_session::ast::ChatLog) -> (usize, usize, usize, usize) {
    let mut human = 0;
    let mut agent = 0;
    let mut corrections = 0;
    let mut continued = 0;
    for s in &log.sections {
        match s {
            Section::Session(_) => {}
            Section::HumanTurn { .. } => human += 1,
            Section::AgentTurn { .. } => agent += 1,
            Section::CourseCorrection { .. } => corrections += 1,
            Section::ContinuedSession(_) => continued += 1,
        }
    }
    (human, agent, corrections, continued)
}

// ── Home sandbox fixtures ──────────────────────────────────────────

#[test]
fn parses_initial_sandbox_setup() {
    let log = parse_fixture("1-initial-sandbox-setup.chat.md");
    assert_eq!(log.version, "0.1.0");
    let (human, agent, _, _) = count_sections(&log);
    assert!(human > 0, "should have human turns");
    assert!(agent > 0, "should have agent turns");
}

#[test]
fn parses_kitty_terminal_and_serena_setup() {
    let log = parse_fixture("2-kitty-terminal-and-serena-mcp-setup.chat.md");
    assert_eq!(log.version, "0.1.0");
    let (human, agent, _, _) = count_sections(&log);
    assert!(human > 0);
    assert!(agent > 0);
}

#[test]
fn parses_serena_on_demand_and_new_project_docs() {
    let log = parse_fixture("3-serena-on-demand-and-new-project-docs.chat.md");
    assert_eq!(log.version, "0.1.0");
}

#[test]
fn parses_replace_gnome_keyring_with_keepassxc() {
    let log = parse_fixture("9-replace-gnome-keyring-with-keepassxc.chat.md");
    assert_eq!(log.version, "0.1.0");
    let (_, _, corrections, _) = count_sections(&log);
    assert!(corrections > 0, "this session has course corrections");
}

#[test]
fn parses_reduce_keepassxc_prompts_in_tests() {
    let log = parse_fixture("11-reduce-keepassxc-prompts-in-tests.chat.md");
    assert_eq!(log.version, "0.1.0");
}

#[test]
fn parses_replace_sbt_credentials_with_keepassxc() {
    let log = parse_fixture("13-replace-sbt-credentials-with-keepassxc.chat.md");
    assert_eq!(log.version, "0.1.0");
}

#[test]
fn parses_consolidate_memory_and_document_checkpoints() {
    let log = parse_fixture("17-consolidate-memory-and-document-checkpoints.chat.md");
    assert_eq!(log.version, "0.1.0");
    let (_, _, corrections, _) = count_sections(&log);
    assert!(corrections > 0, "this session has course corrections");
}

// ── Other project fixtures ─────────────────────────────────────────

#[test]
fn parses_orion_add_new_pkgs_root() {
    let log = parse_fixture("Add-new-pkgs-root.chat.md");
    assert_eq!(log.version, "0.1.0");
}

#[test]
fn parses_phoenix_setting_up_review_apps_with_cdk() {
    let log = parse_fixture("86-setting-up-review-apps-with-aws-cdk.chat.md");
    assert_eq!(log.version, "0.1.0");
    let (human, agent, _, _) = count_sections(&log);
    assert!(human > 0);
    assert!(agent > 0);
}

#[test]
fn parses_rooster_migrate_to_circe_architecture() {
    let log = parse_fixture("40-migrate-to-circe-architecture.chat.md");
    assert_eq!(log.version, "0.1.0");
}

#[test]
fn parses_rooster_finish_migration_to_helidon_nima() {
    let log = parse_fixture("45-finish-migration-to-helidon-nima-and-graalvm.chat.md");
    assert_eq!(log.version, "0.1.0");
}

// ── Versioned section separators ──────────────────────────────────

#[test]
fn versioned_sections_are_skipped_in_session_block() {
    let log = parse_fixture("versioned-sections-demo.chat.md");
    let session = log.sections.iter().find_map(|s| {
        if let Section::Session(meta) = s { Some(meta) } else { None }
    }).expect("should have a session");
    assert_eq!(session.title, "Testing versioned section separators");
    assert_eq!(session.date, "2026-04-11 12:00 -05:00");
    assert_eq!(session.branch, "1-implement-chat-log-viewer-cli");
    assert_eq!(session.project, "session-log-viewer");
    assert_eq!(session.participants.len(), 2);
}

#[test]
fn versioned_sections_are_skipped_in_course_correction_body() {
    let log = parse_fixture("versioned-sections-demo.chat.md");
    let cc = log.sections.iter().find_map(|s| {
        if let Section::CourseCorrection { topic, body } = s { Some((topic, body)) } else { None }
    }).expect("should have a course correction");
    assert_eq!(cc.0, "Versioned body content test");
    assert!(cc.1.contains("Why this matters"), "body should contain v0.1.0 content");
    assert!(!cc.1.contains("should be skipped"), "body should not contain v0.2.0 content");
}

#[test]
fn versioned_sections_are_skipped_in_continued_session() {
    let log = parse_fixture("versioned-sections-demo.chat.md");
    let continued = log.sections.iter().find_map(|s| {
        if let Section::ContinuedSession(meta) = s { Some(meta) } else { None }
    }).expect("should have a continued session");
    assert_eq!(continued.title, "Versioned continued test");
    assert_eq!(continued.date, "2026-04-11 14:00 -05:00");
}

#[test]
fn turns_after_versioned_blocks_are_parsed() {
    let log = parse_fixture("versioned-sections-demo.chat.md");
    let (human, agent, _, _) = count_sections(&log);
    assert_eq!(human, 3, "should have 3 human turns");
    assert_eq!(agent, 1, "should have 1 agent turn");
}

// ── Tool call parsing ─────────────────────────────────────────────

#[test]
fn agent_turns_have_tool_calls_parsed() {
    let log = parse_fixture("17-consolidate-memory-and-document-checkpoints.chat.md");
    let first_agent = log.sections.iter().find_map(|s| {
        if let Section::AgentTurn { tool_calls, .. } = s {
            if !tool_calls.is_empty() {
                return Some(tool_calls.clone());
            }
        }
        None
    });
    assert!(
        first_agent.is_some(),
        "should have at least one agent turn with tool calls"
    );
    let tool_calls = first_agent.unwrap();
    assert!(tool_calls.len() >= 2, "first agent turn should have at least 2 tool calls");
}

// ── Cross-cutting structural assertions ────────────────────────────

#[test]
fn all_fixtures_have_session_metadata() {
    let fixtures_dir = Path::new("tests/fixtures");
    for entry in fs::read_dir(fixtures_dir).expect("fixtures dir should exist") {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if !name.ends_with(".chat.md") {
            continue;
        }
        let log = parse_fixture(&name);
        let has_session = log.sections.iter().any(|s| matches!(s, Section::Session(_)));
        assert!(has_session, "{} should have a Session section", name);
    }
}

#[test]
fn all_fixtures_have_at_least_one_turn() {
    let fixtures_dir = Path::new("tests/fixtures");
    for entry in fs::read_dir(fixtures_dir).expect("fixtures dir should exist") {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if !name.ends_with(".chat.md") {
            continue;
        }
        let log = parse_fixture(&name);
        let (human, agent, _, _) = count_sections(&log);
        assert!(
            human + agent > 0,
            "{} should have at least one turn",
            name
        );
    }
}

#[test]
fn session_metadata_has_required_fields() {
    let fixtures_dir = Path::new("tests/fixtures");
    for entry in fs::read_dir(fixtures_dir).expect("fixtures dir should exist") {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if !name.ends_with(".chat.md") {
            continue;
        }
        let log = parse_fixture(&name);
        for section in &log.sections {
            if let Section::Session(meta) = section {
                assert!(!meta.title.is_empty(), "{}: title should not be empty", name);
                assert!(!meta.date.is_empty(), "{}: date should not be empty", name);
                assert!(
                    !meta.participants.is_empty(),
                    "{}: participants should not be empty",
                    name
                );
            }
        }
    }
}

// ── Magic wand + angle bracket integration ───────────────────────

#[test]
fn magic_wand_angle_brackets_render_correctly() {
    // Bug replica from secret-agent session log: NovaMage asking about /proc/<pid>/exe.
    // Loggers use magic wand to write raw < and > for readability. Parser escapes
    // them to &lt;/&gt;, renderer preserves them as visible angle brackets in HTML.
    let log = parse_fixture("magic-wand-angle-brackets.chat.md");
    let html = renderer::render(&log);

    assert!(
        html.contains("/proc/&lt;pid&gt;/exe"),
        "literal <pid> from magic wand should render as visible angle brackets"
    );
}

#[test]
fn magic_wand_multiple_angle_brackets_in_one_turn() {
    let log = parse_fixture("magic-wand-angle-brackets.chat.md");
    let html = renderer::render(&log);

    // Multiple different angle bracket patterns in the same magic wand block
    assert!(
        html.contains("/proc/&lt;pid&gt;/maps"),
        "multiple angle bracket patterns should all survive in same turn"
    );
    assert!(
        html.contains("x &lt; 5"),
        "less-than comparisons should render correctly"
    );
    assert!(
        html.contains("y &gt; 3"),
        "greater-than comparisons should render correctly"
    );
}

#[test]
fn magic_wand_ampersand_unescaped() {
    let log = parse_fixture("magic-wand-angle-brackets.chat.md");
    let html = renderer::render(&log);

    // 2>&1 inside magic wand: > escaped to &gt; by parser, & passes through
    // to markdown then html_escape produces &amp;
    assert!(
        html.contains("2&gt;&amp;1"),
        "ampersand and angle bracket in shell redirect should render correctly"
    );
}

#[test]
fn magic_wand_escaped_markers_in_content() {
    // The only things that MUST be escaped inside a magic wand block are the
    // magic wand markers themselves. They should render as visible text.
    let log = parse_fixture("magic-wand-angle-brackets.chat.md");
    let html = renderer::render(&log);

    assert!(
        html.contains("&lt;!-- Literal magic wand"),
        "escaped magic wand opener in content should render as visible text"
    );
    assert!(
        html.contains("&lt;!-- 🪄 --&gt;"),
        "escaped magic wand closer in content should render as visible text"
    );
}

#[test]
fn magic_wand_does_not_affect_unrelated_turns() {
    // Turns without magic wand should still work normally
    let log = parse_fixture("magic-wand-angle-brackets.chat.md");
    let (human, agent, _, _) = count_sections(&log);
    assert_eq!(human, 2, "should have 2 human turns");
    assert_eq!(agent, 2, "should have 2 agent turns");
}
