/// Parser for Magaran chat log format (.chat.md files).
///
/// Implements a line-by-line state machine that reads the file and produces
/// a ChatLog AST according to the magaran/v0.1.0 specification.

use crate::ast::*;

const DELIM_70: &str = "======================================================================";

pub fn parse(input: &str) -> Result<ChatLog, String> {
    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return Err("Empty file".to_string());
    }

    let version = parse_version_line(lines[0])?;
    let mut sections = Vec::new();
    let mut participants: Vec<Participant> = Vec::new();
    let mut i = 1;

    while i < lines.len() {
        let line = lines[i];

        // Skip blank lines between sections
        if line.trim().is_empty() {
            i += 1;
            continue;
        }

        // Check for 70 = delimiter
        if line == DELIM_70 {
            let (section, new_i) = parse_delimited_block(&lines, i, &mut participants)?;
            sections.push(section);
            i = new_i;
            continue;
        }

        // Check for literal content block (shouldn't appear outside a turn, but handle gracefully)
        if line.trim() == "<!-- Literal magic wand 🪄 -->" {
            i += 1;
            continue;
        }

        // Check for human turn header: ## <participant>
        if let Some(speaker) = try_parse_human_header(line, &participants) {
            let (content, new_i) = collect_turn_content(&lines, i + 1, &participants);
            sections.push(Section::HumanTurn { speaker, content });
            i = new_i;
            continue;
        }

        // Check for agent turn header: **** <participant>🤖 ****
        if let Some(speaker) = try_parse_agent_header(line, &participants) {
            let (tool_calls, content, new_i) =
                collect_agent_turn_content(&lines, i + 1, &participants);
            sections.push(Section::AgentTurn {
                speaker,
                tool_calls,
                content,
            });
            i = new_i;
            continue;
        }

        // Unknown line, skip
        i += 1;
    }

    Ok(ChatLog { version, sections })
}

fn parse_version_line(line: &str) -> Result<String, String> {
    // Expected: <!-- magaran/vX.Y.Z -->
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("<!-- magaran/v") {
        if let Some(version) = rest.strip_suffix(" -->") {
            return Ok(version.to_string());
        }
    }
    Err(format!(
        "Invalid version line: expected '<!-- magaran/vX.Y.Z -->', got '{}'",
        line
    ))
}

fn parse_delimited_block(
    lines: &[&str],
    start: usize,
    participants: &mut Vec<Participant>,
) -> Result<(Section, usize), String> {
    // We're at the opening ====...==== line. Peek at the next non-blank line to determine block type.
    let mut next_i = start + 1;
    while next_i < lines.len() && lines[next_i].trim().is_empty() {
        next_i += 1;
    }
    if next_i >= lines.len() {
        return Err("Unexpected end of file after delimiter".to_string());
    }

    let next_line = lines[next_i];

    // Session block: "# Session: <title>"
    if let Some(title) = next_line.strip_prefix("# Session: ") {
        return parse_session_block(lines, next_i, title.trim(), participants);
    }

    // Long continued session: "# Continued session: <title>"
    if let Some(title) = next_line.strip_prefix("# Continued session: ") {
        return parse_long_continued_session(lines, next_i, title.trim(), participants);
    }

    // Centered content — could be course correction or short continued session
    let trimmed = next_line.trim();

    if trimmed == "COURSE CORRECTION:" {
        return parse_course_correction(lines, start);
    }

    // Also handle "COURSE CORRECTION: <topic>" on a single line
    if let Some(topic) = trimmed.strip_prefix("COURSE CORRECTION: ") {
        return parse_course_correction_single_line(lines, start, topic.trim());
    }

    if let Some(title) = trimmed.strip_prefix("Continued session: ") {
        return parse_short_continued_session(lines, start, title.trim());
    }

    Err(format!(
        "Unknown delimited block at line {}: '{}'",
        next_i + 1,
        next_line
    ))
}

fn parse_session_block(
    lines: &[&str],
    title_line: usize,
    title: &str,
    participants: &mut Vec<Participant>,
) -> Result<(Section, usize), String> {
    // title_line is the "# Session: <title>" line
    // Then metadata lines until closing ====
    let mut i = title_line + 1;
    let mut date = String::new();
    let mut branch = String::new();
    let mut project = String::new();
    let mut parts: Vec<Participant> = Vec::new();

    while i < lines.len() && lines[i] != DELIM_70 {
        let line = lines[i].trim();
        if let Some(val) = line.strip_prefix("- Date: ") {
            date = val.to_string();
        } else if let Some(val) = line.strip_prefix("- Branch: ") {
            branch = val.trim_matches('`').to_string();
        } else if let Some(val) = line.strip_prefix("- Project: ") {
            project = val.to_string();
        } else if let Some(val) = line.strip_prefix("- Participants: ") {
            parts = parse_participants(val);
        }
        i += 1;
    }

    // Skip closing delimiter
    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    *participants = parts.clone();

    Ok((
        Section::Session(SessionMeta {
            title: title.to_string(),
            date,
            branch,
            project,
            participants: parts,
        }),
        i,
    ))
}

fn parse_participants(input: &str) -> Vec<Participant> {
    input
        .split(", ")
        .map(|p| {
            let trimmed = p.trim();
            let is_agent = trimmed.contains("🤖");
            Participant {
                display_name: trimmed.to_string(),
                is_agent,
            }
        })
        .collect()
}

fn parse_long_continued_session(
    lines: &[&str],
    title_line: usize,
    title: &str,
    participants: &mut Vec<Participant>,
) -> Result<(Section, usize), String> {
    let mut i = title_line + 1;
    let mut date = String::new();
    let mut branch = None;
    let mut project = None;
    let mut parts = None;

    while i < lines.len() && lines[i] != DELIM_70 {
        let line = lines[i].trim();
        if let Some(val) = line.strip_prefix("- Date: ") {
            date = val.to_string();
        } else if let Some(val) = line.strip_prefix("- Branch: ") {
            branch = Some(val.trim_matches('`').to_string());
        } else if let Some(val) = line.strip_prefix("- Project: ") {
            project = Some(val.to_string());
        } else if let Some(val) = line.strip_prefix("- Participants: ") {
            let p = parse_participants(val);
            *participants = p.clone();
            parts = Some(p);
        }
        i += 1;
    }

    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    Ok((
        Section::ContinuedSession(ContinuedSessionMeta {
            title: title.to_string(),
            date,
            branch,
            project,
            participants: parts,
        }),
        i,
    ))
}

fn parse_short_continued_session(
    lines: &[&str],
    start: usize,
    title: &str,
) -> Result<(Section, usize), String> {
    // start is opening ====
    // start+1 is centered "Continued session: <title>"
    // start+2 is centered "Date: <date>"
    // start+3 is closing ====
    let mut date = String::new();
    let mut i = start + 2;

    while i < lines.len() && lines[i] != DELIM_70 {
        let trimmed = lines[i].trim();
        if let Some(val) = trimmed.strip_prefix("Date: ") {
            date = val.to_string();
        }
        i += 1;
    }

    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    Ok((
        Section::ContinuedSession(ContinuedSessionMeta {
            title: title.to_string(),
            date,
            branch: None,
            project: None,
            participants: None,
        }),
        i,
    ))
}

fn parse_course_correction(
    lines: &[&str],
    start: usize,
) -> Result<(Section, usize), String> {
    // start: opening ====
    // start+1: centered "COURSE CORRECTION:"
    // start+2: centered topic
    // start+3: middle ====
    // Then body lines until blank line + closing ====
    let topic = lines.get(start + 2).unwrap_or(&"").trim().to_string();
    let mut i = start + 3;

    // Skip middle delimiter
    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    // Collect body until closing delimiter
    let mut body_lines = Vec::new();
    while i < lines.len() && lines[i] != DELIM_70 {
        body_lines.push(lines[i]);
        i += 1;
    }

    // Remove trailing blank lines from body
    while body_lines.last().is_some_and(|l| l.trim().is_empty()) {
        body_lines.pop();
    }

    let body = body_lines.join("\n");

    // Skip closing delimiter
    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    Ok((Section::CourseCorrection { topic, body }, i))
}

fn parse_course_correction_single_line(
    lines: &[&str],
    start: usize,
    topic: &str,
) -> Result<(Section, usize), String> {
    // start: opening ====
    // start+1: centered "COURSE CORRECTION: <topic>" (single line)
    // start+2: middle ==== (or body starts directly if only 2 delimiters)
    let mut i = start + 2;

    // Skip middle delimiter if present
    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    // Skip blank lines before body
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }

    // Collect body until closing delimiter
    let mut body_lines = Vec::new();
    while i < lines.len() && lines[i] != DELIM_70 {
        body_lines.push(lines[i]);
        i += 1;
    }

    // Remove trailing blank lines from body
    while body_lines.last().is_some_and(|l| l.trim().is_empty()) {
        body_lines.pop();
    }

    let body = body_lines.join("\n");

    // Skip closing delimiter
    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    Ok((Section::CourseCorrection {
        topic: topic.to_string(),
        body,
    }, i))
}

fn try_parse_human_header(line: &str, participants: &[Participant]) -> Option<String> {
    let name = line.strip_prefix("## ")?;
    // Verify it's a known participant
    for p in participants {
        if !p.is_agent && p.turn_header_name() == name {
            return Some(name.to_string());
        }
    }
    // If no participants parsed yet (shouldn't happen in valid files), accept any ## header
    if participants.is_empty() {
        return Some(name.to_string());
    }
    None
}

fn try_parse_agent_header(line: &str, participants: &[Participant]) -> Option<String> {
    let inner = line.strip_prefix("**** ")?.strip_suffix(" ****")?;
    // Verify it's a known agent participant
    for p in participants {
        if p.is_agent && p.turn_header_name() == inner {
            return Some(inner.to_string());
        }
    }
    if participants.is_empty() {
        return Some(inner.to_string());
    }
    None
}

fn is_turn_header(line: &str, participants: &[Participant]) -> bool {
    try_parse_human_header(line, participants).is_some()
        || try_parse_agent_header(line, participants).is_some()
}

fn is_section_boundary(line: &str, participants: &[Participant]) -> bool {
    line == DELIM_70 || is_turn_header(line, participants)
}

fn collect_turn_content(
    lines: &[&str],
    start: usize,
    participants: &[Participant],
) -> (String, usize) {
    let mut content_lines = Vec::new();
    let mut i = start;
    let mut in_literal = false;

    while i < lines.len() {
        let line = lines[i];

        // Handle literal content blocks
        if line.trim() == "<!-- Literal magic wand 🪄 -->" {
            in_literal = true;
            i += 1;
            continue;
        }
        if line.trim() == "<!-- 🪄 -->" {
            in_literal = false;
            i += 1;
            continue;
        }

        if in_literal {
            content_lines.push(strip_tab(line));
            i += 1;
            continue;
        }

        // Stop at section boundaries
        if is_section_boundary(line, participants) {
            break;
        }

        // Skip blank lines (they're part of content spacing)
        if line.trim().is_empty() {
            content_lines.push(String::new());
            i += 1;
            continue;
        }

        // Regular tab-indented content
        content_lines.push(strip_tab(line));
        i += 1;
    }

    // Trim trailing empty lines
    while content_lines.last().is_some_and(|l| l.is_empty()) {
        content_lines.pop();
    }

    (content_lines.join("\n"), i)
}

fn collect_agent_turn_content(
    lines: &[&str],
    start: usize,
    participants: &[Participant],
) -> (Vec<ToolCall>, String, usize) {
    let mut tool_calls = Vec::new();
    let mut i = start;

    // First, collect any tool call lines (flush left, starting with "> ")
    while i < lines.len() {
        let line = lines[i];
        if let Some(tc) = try_parse_tool_call(line) {
            tool_calls.push(tc);
            i += 1;
        } else {
            break;
        }
    }

    // Then collect regular content
    let (content, new_i) = collect_turn_content(lines, i, participants);

    (tool_calls, content, new_i)
}

fn try_parse_tool_call(line: &str) -> Option<ToolCall> {
    let rest = line.strip_prefix("> ")?;
    // Next should be an emoji followed by a space
    // Emojis can be multi-byte, so find the first space after the initial character(s)
    let mut chars = rest.chars();
    let first_char = chars.next()?;

    // Collect emoji characters (some emojis are multi-codepoint)
    let mut emoji = String::new();
    emoji.push(first_char);

    // Consume variation selectors and zero-width joiners that may follow
    let rest_str: String = chars.collect();
    let mut remaining = rest_str.as_str();

    // Check for compound emojis (emoji + variation selector + ZWJ sequences)
    while let Some(c) = remaining.chars().next() {
        if c == '\u{fe0f}' || c == '\u{200d}' {
            emoji.push(c);
            remaining = &remaining[c.len_utf8()..];
            // After ZWJ, consume the next character too
            if c == '\u{200d}' {
                if let Some(next) = remaining.chars().next() {
                    emoji.push(next);
                    remaining = &remaining[next.len_utf8()..];
                }
            }
        } else {
            break;
        }
    }

    // Expect a space separator
    let remaining = remaining.strip_prefix(' ')?;

    Some(ToolCall {
        emoji,
        description: remaining.to_string(),
    })
}

fn strip_tab(line: &str) -> String {
    if let Some(rest) = line.strip_prefix('\t') {
        rest.to_string()
    } else {
        line.to_string()
    }
}
