//! Integration tests for the HTML renderer.
//!
//! Tests verify key rendering behaviors: escaping, sanitization,
//! redaction placeholders, table structure, and tool call rendering.

use view_session::ast::*;
use view_session::renderer;

fn minimal_chat_log(sections: Vec<Section>) -> ChatLog {
    let mut all_sections = vec![Section::Session(SessionMeta {
        title: "Test Session".to_string(),
        date: "2026-04-11 12:00 -05:00".to_string(),
        branch: "test-branch".to_string(),
        project: "test-project".to_string(),
        participants: vec![
            Participant {
                display_name: "Alice (alice)".to_string(),
                is_agent: false,
            },
            Participant {
                display_name: "Bot🤖".to_string(),
                is_agent: true,
            },
        ],
    })];
    all_sections.extend(sections);
    ChatLog {
        version: "0.1.0".to_string(),
        sections: all_sections,
    }
}

#[test]
fn redaction_placeholders_render_as_guillemets() {
    let log = minimal_chat_log(vec![Section::AgentTurn {
        speaker: "Bot🤖".to_string(),
        tool_calls: vec![],
        content: "Contact &lt;EMAIL&gt; for details.".to_string(),
    }]);
    let html = renderer::render(&log);
    assert!(html.contains("‹EMAIL›"), "redaction placeholder should render as guillemets");
    assert!(!html.contains("&lt;EMAIL&gt;"), "raw escaped placeholder should not appear in output");
}

#[test]
fn javascript_urls_are_stripped() {
    let log = minimal_chat_log(vec![Section::AgentTurn {
        speaker: "Bot🤖".to_string(),
        tool_calls: vec![],
        content: "[click me](javascript:alert(1))".to_string(),
    }]);
    let html = renderer::render(&log);
    assert!(!html.contains("javascript:"), "javascript: URLs should be stripped");
    assert!(html.contains("click me"), "link text should still appear");
}

#[test]
fn protocol_relative_urls_are_stripped() {
    let log = minimal_chat_log(vec![Section::AgentTurn {
        speaker: "Bot🤖".to_string(),
        tool_calls: vec![],
        content: "[evil](//evil.example/payload)".to_string(),
    }]);
    let html = renderer::render(&log);
    assert!(!html.contains("evil.example"), "protocol-relative URLs should be stripped");
}

#[test]
fn safe_urls_are_preserved() {
    let log = minimal_chat_log(vec![Section::AgentTurn {
        speaker: "Bot🤖".to_string(),
        tool_calls: vec![],
        content: "[example](https://example.com)".to_string(),
    }]);
    let html = renderer::render(&log);
    assert!(html.contains("https://example.com"), "https URLs should be preserved");
}

#[test]
fn text_with_angle_brackets_is_escaped() {
    let log = minimal_chat_log(vec![Section::HumanTurn {
        speaker: "alice".to_string(),
        content: "Use &lt;script&gt; tags carefully".to_string(),
    }]);
    let html = renderer::render(&log);
    assert!(!html.contains("<script>"), "script tags should be escaped in output");
}

#[test]
fn table_headers_use_th_elements() {
    let log = minimal_chat_log(vec![Section::AgentTurn {
        speaker: "Bot🤖".to_string(),
        tool_calls: vec![],
        content: "| Name | Value |\n|---|---|\n| foo | bar |".to_string(),
    }]);
    let html = renderer::render(&log);
    assert!(html.contains("<th>"), "table headers should use <th> elements");
    assert!(html.contains("<td>"), "table body should use <td> elements");
}

#[test]
fn tool_calls_render_as_separate_bubble() {
    let log = minimal_chat_log(vec![Section::AgentTurn {
        speaker: "Bot🤖".to_string(),
        tool_calls: vec![ToolCall {
            emoji: "📖".to_string(),
            description: "Read config file".to_string(),
        }],
        content: "Done reading.".to_string(),
    }]);
    let html = renderer::render(&log);
    assert!(html.contains("tool-bubble"), "tool calls should be in a tool-bubble div");
    assert!(html.contains("Read config file"), "tool call description should appear");
}

#[test]
fn tool_call_emoji_is_escaped() {
    let log = minimal_chat_log(vec![Section::AgentTurn {
        speaker: "Bot🤖".to_string(),
        tool_calls: vec![ToolCall {
            emoji: "<img>".to_string(),
            description: "malicious emoji".to_string(),
        }],
        content: String::new(),
    }]);
    let html = renderer::render(&log);
    assert!(!html.contains("<img>"), "emoji should be HTML-escaped");
    assert!(html.contains("&lt;img&gt;"), "emoji should appear as escaped entity");
}

#[test]
fn title_is_escaped_in_html_head() {
    let log = ChatLog {
        version: "0.1.0".to_string(),
        sections: vec![Section::Session(SessionMeta {
            title: "Test <script>alert(1)</script>".to_string(),
            date: "2026-04-11 12:00 -05:00".to_string(),
            branch: "test".to_string(),
            project: "test".to_string(),
            participants: vec![Participant {
                display_name: "Alice (alice)".to_string(),
                is_agent: false,
            }],
        })],
    };
    let html = renderer::render(&log);
    assert!(!html.contains("<script>alert(1)</script>"), "title should be escaped in <title>");
}

#[test]
fn course_correction_renders_with_warning_class() {
    let log = minimal_chat_log(vec![Section::CourseCorrection {
        topic: "Important fix".to_string(),
        body: "Something went wrong.\n\n**Why this matters:** It could break things.".to_string(),
    }]);
    let html = renderer::render(&log);
    assert!(html.contains("course-correction"), "should have course-correction class");
    assert!(html.contains("Important fix"), "topic should appear");
}
