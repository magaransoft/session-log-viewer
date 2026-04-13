//! Parser for the Magaran chat log format (`.chat.md` files).
//!
//! Implements a line-by-line state machine that reads the file and produces
//! a [`ChatLog`] AST according to the magaran/v0.1.0 specification.

use crate::ast::*;

const DELIM_70: &str = "======================================================================";

/// The version this parser implements. Lines from higher versions are skipped.
const PARSER_VERSION: (u32, u32, u32) = (0, 1, 0);

/// Parses a `.chat.md` file's contents into a structured [`ChatLog`].
///
/// Returns an error if the version line is missing/invalid or if a delimited
/// block cannot be identified.
pub fn parse(input: &str) -> Result<ChatLog, String> {
    let normalized = input.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.lines().collect();
    if lines.is_empty() {
        return Err("Empty file".to_string());
    }

    let version = parse_version_line(lines[0])?;
    // Only reject incompatible major versions. Minor/patch differences are handled
    // by versioned section separators — the parser skips content from higher
    // minor/patch versions, enabling forward compatibility.
    if let Some(file_ver) = parse_semver(&version) {
        if file_ver.0 != PARSER_VERSION.0 {
            return Err(format!(
                "Incompatible file version: magaran/v{}. This parser supports major version {}.",
                version, PARSER_VERSION.0
            ));
        }
    }
    let mut sections = Vec::new();
    let mut participants: Vec<Participant> = Vec::new();
    let mut i = 1;

    // Skip blank lines after version identifier, then require a session block delimiter
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }
    if i >= lines.len() || lines[i] != DELIM_70 {
        return Err("Expected session block immediately after version identifier.".to_string());
    }

    while i < lines.len() {
        let line = lines[i];

        if line.trim().is_empty() {
            i += 1;
            continue;
        }

        if line == DELIM_70 {
            let (section, new_i) = parse_delimited_block(&lines, i, &mut participants)?;
            sections.push(section);
            i = new_i;
            continue;
        }

        if line.trim() == "<!-- Literal magic wand 🪄 -->" {
            i += 1;
            continue;
        }

        if let Some(speaker) = try_parse_human_header(line, &participants) {
            let (content, new_i) = collect_turn_content(&lines, i + 1, &participants);
            sections.push(Section::HumanTurn { speaker, content });
            i = new_i;
            continue;
        }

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

        i += 1;
    }

    if !matches!(sections.first(), Some(Section::Session(_))) {
        return Err("No session block found. The spec requires a session block as the first content after the version identifier.".to_string());
    }

    Ok(ChatLog { version, sections })
}

/// Extracts the semantic version from the first line (`<!-- magaran/vX.Y.Z -->`).
fn parse_version_line(line: &str) -> Result<String, String> {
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

/// Identifies and dispatches a 70-`=` delimited block to the appropriate parser
/// based on the first non-blank line after the opening delimiter.
fn parse_delimited_block(
    lines: &[&str],
    start: usize,
    participants: &mut Vec<Participant>,
) -> Result<(Section, usize), String> {
    let mut next_i = start + 1;
    while next_i < lines.len() && lines[next_i].trim().is_empty() {
        next_i += 1;
    }
    if next_i >= lines.len() {
        return Err("Unexpected end of file after delimiter".to_string());
    }

    let next_line = lines[next_i];

    if let Some(title) = next_line.strip_prefix("# Session: ") {
        return parse_session_block(lines, next_i, title.trim(), participants);
    }

    if let Some(title) = next_line.strip_prefix("# Continued session: ") {
        return parse_long_continued_session(lines, next_i, title.trim(), participants);
    }

    let trimmed = next_line.trim();

    if trimmed == "COURSE CORRECTION:" {
        return parse_course_correction(lines, start);
    }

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

/// Parses the initial session metadata block (`# Session: <title>` + `- Key: value` lines).
///
/// Updates the shared `participants` list so subsequent turn headers can be matched.
fn parse_session_block(
    lines: &[&str],
    title_line: usize,
    title: &str,
    participants: &mut Vec<Participant>,
) -> Result<(Section, usize), String> {
    let mut i = title_line + 1;
    let mut date = String::new();
    let mut branch = String::new();
    let mut project = String::new();
    let mut parts: Vec<Participant> = Vec::new();

    while i < lines.len() && lines[i] != DELIM_70 {
        let line = lines[i];

        if let Some(ver) = parse_version_separator(line) {
            if is_future_version(ver) {
                i = skip_future_version_content(lines, i + 1);
                continue;
            }
            i += 1;
            continue;
        }

        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix("- Date: ") {
            date = val.to_string();
        } else if let Some(val) = trimmed.strip_prefix("- Branch: ") {
            branch = val.trim_matches('`').to_string();
        } else if let Some(val) = trimmed.strip_prefix("- Project: ") {
            project = val.to_string();
        } else if let Some(val) = trimmed.strip_prefix("- Participants: ") {
            parts = parse_participants(val);
        }
        i += 1;
    }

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

/// Splits a comma-separated participants string into [`Participant`] values.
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

/// Parses a long-format continued session block (left-aligned, full metadata).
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
        let line = lines[i];

        if let Some(ver) = parse_version_separator(line) {
            if is_future_version(ver) {
                i = skip_future_version_content(lines, i + 1);
                continue;
            }
            i += 1;
            continue;
        }

        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix("- Date: ") {
            date = val.to_string();
        } else if let Some(val) = trimmed.strip_prefix("- Branch: ") {
            branch = Some(val.trim_matches('`').to_string());
        } else if let Some(val) = trimmed.strip_prefix("- Project: ") {
            project = Some(val.to_string());
        } else if let Some(val) = trimmed.strip_prefix("- Participants: ") {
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

/// Parses a short-format continued session block (centered, date only).
fn parse_short_continued_session(
    lines: &[&str],
    start: usize,
    title: &str,
) -> Result<(Section, usize), String> {
    let mut date = String::new();
    let mut i = start + 2;

    while i < lines.len() && lines[i] != DELIM_70 {
        let line = lines[i];

        if let Some(ver) = parse_version_separator(line) {
            if is_future_version(ver) {
                i = skip_future_version_content(lines, i + 1);
                continue;
            }
            i += 1;
            continue;
        }

        let trimmed = line.trim();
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

/// Parses a course correction with topic on a separate line (3-delimiter canonical format).
fn parse_course_correction(
    lines: &[&str],
    start: usize,
) -> Result<(Section, usize), String> {
    let topic = lines.get(start + 2).unwrap_or(&"").trim().to_string();
    let mut i = start + 3;

    // Skip future version content in the header section
    while i < lines.len() && lines[i] != DELIM_70 {
        if let Some(ver) = parse_version_separator(lines[i]) {
            if is_future_version(ver) {
                i = skip_future_version_content(lines, i + 1);
                continue;
            }
            i += 1;
            continue;
        }
        i += 1;
    }

    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    let mut body_lines = Vec::new();
    while i < lines.len() && lines[i] != DELIM_70 {
        if let Some(ver) = parse_version_separator(lines[i]) {
            if is_future_version(ver) {
                i = skip_future_version_content(lines, i + 1);
                continue;
            }
            i += 1;
            continue;
        }
        body_lines.push(lines[i]);
        i += 1;
    }

    while body_lines.last().is_some_and(|l| l.trim().is_empty()) {
        body_lines.pop();
    }

    let body = body_lines.join("\n");

    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    Ok((Section::CourseCorrection { topic, body }, i))
}

/// Parses a course correction with topic on the same line as `COURSE CORRECTION:`
/// (2-delimiter variant produced by some converters).
fn parse_course_correction_single_line(
    lines: &[&str],
    start: usize,
    topic: &str,
) -> Result<(Section, usize), String> {
    let mut i = start + 2;

    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }

    let mut body_lines = Vec::new();
    while i < lines.len() && lines[i] != DELIM_70 {
        if let Some(ver) = parse_version_separator(lines[i]) {
            if is_future_version(ver) {
                i = skip_future_version_content(lines, i + 1);
                continue;
            }
            i += 1;
            continue;
        }
        body_lines.push(lines[i]);
        i += 1;
    }

    while body_lines.last().is_some_and(|l| l.trim().is_empty()) {
        body_lines.pop();
    }

    let body = body_lines.join("\n");

    if i < lines.len() && lines[i] == DELIM_70 {
        i += 1;
    }

    Ok((Section::CourseCorrection {
        topic: topic.to_string(),
        body,
    }, i))
}

/// Checks if a line is a `## <human participant>` turn header.
fn try_parse_human_header(line: &str, participants: &[Participant]) -> Option<String> {
    let name = line.strip_prefix("## ")?;
    for p in participants {
        if !p.is_agent && p.turn_header_name() == name {
            return Some(name.to_string());
        }
    }
    if participants.is_empty() {
        return Some(name.to_string());
    }
    None
}

/// Checks if a line is a `**** <agent>🤖 ****` turn header.
fn try_parse_agent_header(line: &str, participants: &[Participant]) -> Option<String> {
    let inner = line.strip_prefix("**** ")?.strip_suffix(" ****")?;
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

/// Returns `true` if the line is any kind of turn header.
fn is_turn_header(line: &str, participants: &[Participant]) -> bool {
    try_parse_human_header(line, participants).is_some()
        || try_parse_agent_header(line, participants).is_some()
}

/// Returns `true` if the line marks a section boundary (delimiter or turn header).
fn is_section_boundary(line: &str, participants: &[Participant]) -> bool {
    line == DELIM_70 || is_turn_header(line, participants)
}

/// Collects tab-indented content lines for a turn, handling literal magic wand blocks.
///
/// Returns the joined content string and the line index where collection stopped.
// Intentionally tolerant of non-tab-indented lines — real-world chat logs may have
// formatting variations from manual editing or format converters.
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

        // Spec requires magic wand to wrap the entire turn content (no partial wrapping).
        // This parser is intentionally tolerant — it accepts markers anywhere within a turn.
        // Other parser implementations may choose to reject partial wrapping per the spec.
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
            // Escape raw < and > in magic wand content so the renderer gets
            // consistent &lt;/&gt; regardless of whether the logger used entity
            // escaping or raw characters inside a magic wand block.
            let stripped = strip_tab(line);
            content_lines.push(stripped.replace('<', "&lt;").replace('>', "&gt;"));
            i += 1;
            continue;
        }

        if is_section_boundary(line, participants) {
            break;
        }

        if line.trim().is_empty() {
            content_lines.push(String::new());
            i += 1;
            continue;
        }

        content_lines.push(strip_tab(line));
        i += 1;
    }

    while content_lines.last().is_some_and(|l| l.is_empty()) {
        content_lines.pop();
    }

    (content_lines.join("\n"), i)
}

/// Collects an agent turn's tool calls (flush-left `> emoji desc` lines) followed
/// by regular tab-indented content.
fn collect_agent_turn_content(
    lines: &[&str],
    start: usize,
    participants: &[Participant],
) -> (Vec<ToolCall>, String, usize) {
    let mut tool_calls = Vec::new();
    let mut i = start;

    // Skip blank lines before tool calls
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }

    while i < lines.len() {
        let line = lines[i];
        if let Some(tc) = try_parse_tool_call(line) {
            tool_calls.push(tc);
            i += 1;
        } else {
            break;
        }
    }

    let (content, new_i) = collect_turn_content(lines, i, participants);
    (tool_calls, content, new_i)
}

/// Attempts to parse a line as a tool call (`> <emoji> <description>`).
///
/// Splits on the first space after `> ` to separate the emoji from the
/// description. This handles all emoji types: simple, variation selectors,
/// ZWJ sequences, skin-tone modifiers, and flag (regional indicator) emojis.
fn try_parse_tool_call(line: &str) -> Option<ToolCall> {
    let rest = line.strip_prefix("> ")?;
    let space_pos = rest.find(' ')?;
    let emoji = &rest[..space_pos];
    let description = &rest[space_pos + 1..];

    if emoji.is_empty() || description.is_empty() {
        return None;
    }

    Some(ToolCall {
        emoji: emoji.to_string(),
        description: description.to_string(),
    })
}

/// Checks if a line is a versioned section separator (`<---magaran/vX.Y.Z--->`)
/// and returns the parsed version tuple if it is.
fn parse_version_separator(line: &str) -> Option<(u32, u32, u32)> {
    if line.len() != 70 || !line.starts_with('<') || !line.ends_with('>') {
        return None;
    }
    let inner = line[1..line.len() - 1].trim_matches('-');
    let version_str = inner.strip_prefix("magaran/v")?;
    parse_semver(version_str)
}

/// Parses a "MAJOR.MINOR.PATCH" string into a tuple.
fn parse_semver(s: &str) -> Option<(u32, u32, u32)> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    Some((
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
    ))
}

/// Returns true if `version` is newer than what this parser supports.
fn is_future_version(version: (u32, u32, u32)) -> bool {
    version > PARSER_VERSION
}

/// Advances past lines belonging to a future version within a delimited block.
/// Stops at the closing `======` delimiter or at a version separator the parser
/// can handle. Returns the new line index.
fn skip_future_version_content(lines: &[&str], start: usize) -> usize {
    let mut i = start;
    while i < lines.len() {
        let line = lines[i];
        if line == DELIM_70 {
            break;
        }
        if let Some(ver) = parse_version_separator(line) {
            if !is_future_version(ver) {
                break;
            }
        }
        i += 1;
    }
    i
}

/// Strips a single leading tab character (structural indentation).
fn strip_tab(line: &str) -> String {
    if let Some(rest) = line.strip_prefix('\t') {
        rest.to_string()
    } else {
        line.to_string()
    }
}
