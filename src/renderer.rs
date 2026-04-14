//! HTML renderer for parsed [`ChatLog`] AST.
//!
//! Produces a self-contained HTML file with embedded CSS, JS, and themes.
//! All styling uses CSS custom properties for theme switching.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::ast::*;
use crate::highlight::Highlighter;
use crate::themes;

/// Renders a parsed [`ChatLog`] into a self-contained HTML string.
///
/// The output includes all CSS (themes, layout, responsive), syntax-highlighted
/// code blocks in both dark and light variants, and a JS-powered theme switcher.
pub fn render(chat_log: &ChatLog) -> String {
    let all_themes = themes::all_themes();
    let theme_css = themes::generate_theme_css(&all_themes);
    let syntax_css = themes::generate_syntax_highlight_css(&all_themes);
    let default_theme_slug = all_themes
        .first()
        .map(|t| t.name.to_lowercase().replace(' ', "-"))
        .unwrap_or_else(|| "midnight".to_string());
    let theme_selector = themes::generate_theme_selector_html(&all_themes, &default_theme_slug);
    let highlighter = Highlighter::new();

    let mut html = String::new();

    // HTML head
    html.push_str(&format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{default_theme_slug}">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Session: {escaped_title}</title>
<style>
{theme_css}
{base_css}
{syntax_css}
</style>
</head>
<body>
"#,
        default_theme_slug = default_theme_slug,
        escaped_title = html_escape(&get_session_title(chat_log)),
        theme_css = theme_css,
        base_css = BASE_CSS,
        syntax_css = syntax_css,
    ));

    // Render sections
    let mut first_session = true;
    for section in &chat_log.sections {
        match section {
            Section::Session(meta) => {
                if first_session {
                    html.push_str(&render_session_header(meta, &theme_selector));
                    first_session = false;
                }
            }
            Section::HumanTurn { speaker, content } => {
                html.push_str(&render_human_turn(speaker, content, &highlighter));
            }
            Section::AgentTurn {
                speaker,
                tool_calls,
                content,
            } => {
                html.push_str(&render_agent_turn(
                    speaker,
                    tool_calls,
                    content,
                    &highlighter,
                ));
            }
            Section::CourseCorrection { topic, body } => {
                html.push_str(&render_course_correction(topic, body, &highlighter));
            }
            Section::ContinuedSession(meta) => {
                html.push_str(&render_continued_session(meta));
            }
        }
    }

    // Close the <div class="chat"> opened by render_session_header().
    // A Session section is always present — the parser rejects files without one.
    html.push_str("</div>\n");
    html.push_str(SCROLL_SCRIPT);
    html.push_str("</body>\n</html>\n");

    html
}

/// Extracts the session title from the first `Session` section, or falls back to "Untitled Session".
fn get_session_title(chat_log: &ChatLog) -> String {
    for section in &chat_log.sections {
        if let Section::Session(meta) = section {
            return meta.title.clone();
        }
    }
    "Untitled Session".to_string()
}

/// Renders the initial session header (title bar) and sticky metadata bar with theme picker.
fn render_session_header(meta: &SessionMeta, theme_selector: &str) -> String {
    let participants: Vec<String> = meta
        .participants
        .iter()
        .map(|p| p.display_name.clone())
        .collect();

    format!(
        r#"<div class="header">
  <h1>Session: {title}</h1>
</div>
<div class="meta-bar">
  <div class="meta">
    <span>{date}</span>
    <span class="sep">|</span>
    <span><code>{branch}</code></span>
    <span class="sep">|</span>
    <span>{project}</span>
    <span class="sep">|</span>
    <span>{participants}</span>
  </div>
  <div class="theme-picker">{theme_selector}</div>
</div>
<div class="chat">
"#,
        title = html_escape(&meta.title),
        date = html_escape(&meta.date),
        branch = html_escape(&meta.branch),
        project = html_escape(&meta.project),
        participants = html_escape(&participants.join(", ")),
        theme_selector = theme_selector,
    )
}

/// Renders a human turn as a right-aligned chat bubble.
fn render_human_turn(speaker: &str, content: &str, highlighter: &Highlighter) -> String {
    let rendered_content = render_markdown(content, highlighter);
    format!(
        r#"<div class="turn human">
  <div class="bubble">
    <div class="speaker">{speaker}</div>
    <div class="content">{content}</div>
  </div>
</div>
"#,
        speaker = html_escape(speaker),
        content = rendered_content,
    )
}

/// Renders an agent turn: centered tool-call bubble (if any) followed by a left-aligned chat bubble.
fn render_agent_turn(
    speaker: &str,
    tool_calls: &[ToolCall],
    content: &str,
    highlighter: &Highlighter,
) -> String {
    let mut html = String::new();

    // Tool calls in a centered bubble
    if !tool_calls.is_empty() {
        html.push_str("<div class=\"tool-bubble\">\n");
        for tc in tool_calls {
            html.push_str(&format!(
                "  <div class=\"tool-call\"><span class=\"emoji\">{emoji}</span>{desc}</div>\n",
                emoji = html_escape(&tc.emoji),
                desc = html_escape(&tc.description),
            ));
        }
        html.push_str("</div>\n");
    }

    // Agent message bubble (only if there's content)
    if !content.trim().is_empty() {
        let rendered_content = render_markdown(content, highlighter);
        html.push_str(&format!(
            r#"<div class="turn agent">
  <div class="bubble">
    <div class="speaker">{speaker}</div>
    <div class="content">{content}</div>
  </div>
</div>
"#,
            speaker = html_escape(speaker),
            content = rendered_content,
        ));
    }

    html
}

/// Renders a course correction as a full-width warning banner with red left accent.
fn render_course_correction(topic: &str, body: &str, highlighter: &Highlighter) -> String {
    let rendered_body = render_markdown(body, highlighter);
    format!(
        r#"<div class="course-correction">
  <div class="cc-header">⚠️ COURSE CORRECTION</div>
  <div class="cc-topic">{topic}</div>
  <div class="cc-body">{body}</div>
</div>
"#,
        topic = html_escape(topic),
        body = rendered_body,
    )
}

/// Renders a continued session boundary as a centered horizontal divider.
fn render_continued_session(meta: &ContinuedSessionMeta) -> String {
    format!(
        r#"<div class="continued">
  <div class="divider-text">
    {title}<br>
    <span class="continued-date">{date}</span>
  </div>
</div>
"#,
        title = html_escape(&meta.title),
        date = html_escape(&meta.date),
    )
}

/// Converts markdown content to HTML with syntax-highlighted code blocks.
///
/// Protects paired `&lt;...&gt;` patterns from being consumed by the markdown parser,
/// then unescapes remaining unpaired entities before markdown processing.
fn render_markdown(input: &str, highlighter: &Highlighter) -> String {
    // Protect paired &lt;...&gt; patterns (like &lt;pid&gt;, &lt;EMAIL&gt;) from being
    // swallowed by the markdown parser as HTML tags. Converts them to temporary PUA
    // characters, restored to &lt;/&gt; after markdown rendering.
    let preserved = preserve_escaped_angle_brackets(input);
    // Unescape remaining unpaired &lt;/&gt; (e.g., "1 &lt; 2", code blocks with angle brackets).
    let unescaped = preserved.replace("&lt;", "<").replace("&gt;", ">");

    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TABLES);

    let parser = Parser::new_ext(&unescaped, options);

    let mut html_output = String::new();
    let mut code_block_lang = String::new();
    let mut in_code_block = false;
    let mut code_block_content = String::new();
    let mut in_table_head = false;

    for event in parser {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code_block = true;
                code_block_content.clear();
                code_block_lang = match kind {
                    CodeBlockKind::Fenced(lang) => lang.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                if code_block_lang.is_empty() {
                    // No language specified, render as plain code
                    html_output.push_str("<pre class=\"code-block\"><code>");
                    html_output.push_str(&html_escape(&code_block_content));
                    html_output.push_str("</code></pre>");
                } else {
                    let (dark_html, light_html) =
                        highlighter.highlight(&code_block_content, &code_block_lang);
                    html_output.push_str(&format!(
                        r#"<div class="code-block code-dark">{}</div><div class="code-block code-light">{}</div>"#,
                        dark_html, light_html
                    ));
                }
            }
            Event::Text(text) => {
                if in_code_block {
                    code_block_content.push_str(&text);
                } else {
                    html_output.push_str(&html_escape(&text));
                }
            }
            Event::Code(code) => {
                html_output.push_str("<code>");
                html_output.push_str(&html_escape(&code));
                html_output.push_str("</code>");
            }
            Event::Start(ref tag) => {
                if matches!(tag, Tag::TableHead) {
                    in_table_head = true;
                }
                html_output.push_str(&tag_to_html_open(tag, in_table_head));
            }
            Event::End(ref tag) => {
                html_output.push_str(&tag_end_to_html(tag, in_table_head));
                if matches!(tag, TagEnd::TableHead) {
                    in_table_head = false;
                }
            }
            Event::SoftBreak => {
                html_output.push('\n');
            }
            Event::HardBreak => {
                html_output.push_str("<br>");
            }
            Event::Html(h) => {
                html_output.push_str(&html_escape(&h));
            }
            _ => {}
        }
    }

    restore_escaped_angle_brackets(&html_output)
}

/// Maps a pulldown-cmark opening tag to its HTML equivalent.
fn tag_to_html_open(tag: &Tag, in_table_head: bool) -> String {
    match tag {
        Tag::Paragraph => "<p>".to_string(),
        Tag::Heading { level, .. } => format!("<h{}>", *level as u8),
        Tag::BlockQuote(_) => "<blockquote>".to_string(),
        Tag::List(Some(start)) => format!("<ol start=\"{}\">", start),
        Tag::List(None) => "<ul>".to_string(),
        Tag::Item => "<li>".to_string(),
        Tag::Emphasis => "<em>".to_string(),
        Tag::Strong => "<strong>".to_string(),
        Tag::Strikethrough => "<del>".to_string(),
        Tag::Link { dest_url, title, .. } => {
            let safe_url = sanitize_url(dest_url);
            if title.is_empty() {
                format!("<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">", html_escape(&safe_url))
            } else {
                format!(
                    "<a href=\"{}\" title=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">",
                    html_escape(&safe_url),
                    html_escape(title)
                )
            }
        }
        Tag::Table(_) => "<table>".to_string(),
        Tag::TableHead => "<thead>".to_string(),
        Tag::TableRow => "<tr>".to_string(),
        Tag::TableCell => {
            if in_table_head { "<th>".to_string() } else { "<td>".to_string() }
        }
        Tag::CodeBlock(_) => String::new(), // handled separately
        _ => String::new(),
    }
}

/// Maps a pulldown-cmark closing tag to its HTML equivalent.
fn tag_end_to_html(tag: &TagEnd, in_table_head: bool) -> String {
    match tag {
        TagEnd::Paragraph => "</p>".to_string(),
        TagEnd::Heading(level) => format!("</h{}>", *level as u8),
        TagEnd::BlockQuote(_) => "</blockquote>".to_string(),
        TagEnd::List(true) => "</ol>".to_string(),
        TagEnd::List(false) => "</ul>".to_string(),
        TagEnd::Item => "</li>".to_string(),
        TagEnd::Emphasis => "</em>".to_string(),
        TagEnd::Strong => "</strong>".to_string(),
        TagEnd::Strikethrough => "</del>".to_string(),
        TagEnd::Link => "</a>".to_string(),
        TagEnd::Table => "</table>".to_string(),
        TagEnd::TableHead => "</thead>".to_string(),
        TagEnd::TableRow => "</tr>".to_string(),
        TagEnd::TableCell => {
            if in_table_head { "</th>".to_string() } else { "</td>".to_string() }
        }
        TagEnd::CodeBlock => String::new(),
        _ => String::new(),
    }
}

/// Strips dangerous URL schemes, allowing only http, https, mailto, and relative URLs.
fn sanitize_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.starts_with("//") {
        return String::new();
    }
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.starts_with('#') {
        return trimmed.to_string();
    }
    if let Some(scheme_end) = trimmed.find(':') {
        let scheme = &trimmed[..scheme_end].to_ascii_lowercase();
        if scheme == "http" || scheme == "https" || scheme == "mailto" {
            return trimmed.to_string();
        }
        // Unknown or dangerous scheme — strip it
        return String::new();
    }
    // No scheme (relative URL) — safe
    trimmed.to_string()
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Unicode Private Use Area characters used as temporary placeholders to protect
/// escaped angle brackets from being swallowed by the markdown parser.
/// Any pre-existing PUA sentinels in the input are escaped first to avoid collision.
const PUA_LT: char = '\u{E000}';
const PUA_GT: char = '\u{E001}';
const PUA_ESC: char = '\u{E002}';

/// Escapes any pre-existing PUA sentinel characters in the input so they aren't
/// confused with our placeholders during restore. Uses U+E002 as an escape prefix:
/// U+E000 → U+E002 U+E000, U+E001 → U+E002 U+E001, U+E002 → U+E002 U+E002.
fn escape_pua_sentinels(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch == PUA_ESC || ch == PUA_LT || ch == PUA_GT {
            result.push(PUA_ESC);
        }
        result.push(ch);
    }
    result
}

/// Protects all `&lt;...&gt;` patterns from being consumed by the markdown parser
/// by replacing them with temporary Unicode PUA characters. Pre-existing PUA
/// characters in the input are escaped first to avoid collision. After markdown
/// rendering, [`restore_escaped_angle_brackets`] converts placeholders back to
/// `&lt;`/`&gt;` and restores any original PUA characters.
fn preserve_escaped_angle_brackets(input: &str) -> String {
    let mut result = escape_pua_sentinels(input);
    let mut search_from = 0;

    loop {
        let Some(start) = result[search_from..].find("&lt;") else {
            break;
        };
        let abs_start = search_from + start;
        let after_open = abs_start + 4; // len of "&lt;"

        let Some(end) = result[after_open..].find("&gt;") else {
            search_from = after_open;
            continue;
        };
        let abs_end = after_open + end;
        let content = &result[after_open..abs_end];

        if content.is_empty() {
            search_from = after_open;
            continue;
        }

        let replace_end = abs_end + 4; // len of "&gt;"
        let replacement = format!("{}{}{}", PUA_LT, content, PUA_GT);
        result.replace_range(abs_start..replace_end, &replacement);
        search_from = abs_start + replacement.len();
    }

    result
}

/// Single-pass restore: converts unescaped PUA_LT/PUA_GT sentinels to `&lt;`/`&gt;`,
/// and restores escaped PUA characters (PUA_ESC + X → X) to their original form.
fn restore_escaped_angle_brackets(html: &str) -> String {
    let mut result = String::with_capacity(html.len());
    let mut chars = html.chars();
    while let Some(ch) = chars.next() {
        if ch == PUA_ESC {
            // Escaped original PUA char — emit the next char verbatim
            if let Some(next) = chars.next() {
                result.push(next);
            }
        } else if ch == PUA_LT {
            result.push_str("&lt;");
        } else if ch == PUA_GT {
            result.push_str("&gt;");
        } else {
            result.push(ch);
        }
    }
    result
}

const BASE_CSS: &str = r#"
* { margin: 0; padding: 0; box-sizing: border-box; }
html { font-size: 16px; }
body {
    background-color: var(--body-bg);
    background-image: var(--body-bg-image);
    background-size: var(--body-bg-size);
    background-position: var(--body-bg-position);
    color: var(--text-color);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    font-size: 1rem;
    line-height: 1.5;
    padding: 0;
}

/* Header */
.header {
    background: var(--header-bg);
    padding: 1.25rem 2.5rem 0.5rem;
    text-align: center;
}
.header h1 {
    color: var(--header-title-color);
    font-size: 1.3rem;
    font-weight: 600;
    margin-bottom: 0.5rem;
}

/* Sticky meta bar */
.meta-bar {
    background: var(--meta-bar-bg);
    border-bottom: var(--meta-bar-border);
    padding: 0.5rem 1.5rem;
    position: sticky;
    top: 0;
    z-index: 100;
    box-shadow: var(--meta-bar-shadow);
    display: flex;
    align-items: center;
    gap: 1rem;
}
.meta-bar .meta {
    flex: 1;
    min-width: 0;
    color: var(--meta-text-color);
    font-size: 1rem;
}
.meta-bar .meta span { margin: 0 0.5rem; }
.meta-bar .meta .sep { opacity: 0.5; }
.meta-bar .meta code {
    background: var(--meta-code-bg);
    padding: 0.125rem 0.375rem;
    border-radius: 0.1875rem;
    color: var(--meta-code-color);
    font-size: 0.9rem;
}

/* Theme picker */
.theme-picker {
    flex-shrink: 0;
}
.theme-buttons {
    display: flex;
    gap: 0.1875rem;
    background: rgba(0, 0, 0, 0.25);
    border-radius: 0.5rem;
    padding: 0.1875rem;
}
.theme-btn {
    background: transparent;
    color: var(--meta-text-color);
    border: none;
    border-radius: 0.3125rem;
    padding: 0.25rem 0.625rem;
    font-size: 0.6875rem;
    font-family: inherit;
    font-weight: 500;
    letter-spacing: 0.02em;
    cursor: pointer;
    transition: background 0.12s, color 0.12s;
    white-space: nowrap;
}
.theme-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: var(--header-title-color);
}
.theme-btn.active {
    background: rgba(255, 255, 255, 0.15);
    color: var(--header-title-color);
    font-weight: 600;
}

/* Chat area */
.chat {
    max-width: 56rem;
    margin: 0 auto;
    padding: 1.5rem 1.25rem;
    background: var(--chat-bg);
    min-height: 100vh;
    box-shadow: var(--chat-shadow);
}

/* Turn layout */
.turn {
    display: flex;
    margin-bottom: 1rem;
}
.turn.human { justify-content: flex-end; }
.turn.agent { justify-content: flex-start; }

/* Bubbles */
.bubble {
    max-width: 65%;
    padding: 0.625rem 0.875rem;
    border-radius: 1.125rem;
    position: relative;
    word-wrap: break-word;
    overflow-wrap: break-word;
}
.turn.human .bubble {
    background: var(--human-bubble-bg);
    color: var(--human-bubble-color);
    border-bottom-right-radius: 0.25rem;
}
.turn.agent .bubble {
    background: var(--agent-bubble-bg);
    color: var(--agent-bubble-color);
    border-bottom-left-radius: 0.25rem;
    border: var(--agent-bubble-border);
}

/* Speaker names */
.speaker {
    font-size: 1.125rem;
    font-weight: 800;
    margin-bottom: 0.375rem;
    letter-spacing: 0.02em;
}
.turn.human .speaker { color: var(--human-speaker-color); }
.turn.agent .speaker { color: var(--agent-speaker-color); }

/* Content inside bubbles */
.content p { margin-bottom: 0.5em; }
.content p:last-child { margin-bottom: 0; }
.content ul, .content ol { margin: 0.5em 0; padding-left: 1.5em; }
.content li { margin-bottom: 0.25em; }
.content a { color: inherit; text-decoration: underline; }
.content table { border-collapse: collapse; margin: 0.5em 0; }
.content td, .content th { border: 0.0625rem solid currentColor; padding: 0.25em 0.5em; opacity: 0.8; }

/* Inline code */
.content code {
    background: var(--code-bg);
    padding: 0.125rem 0.3125rem;
    border-radius: 0.1875rem;
    font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
    font-size: 0.85em;
}
.turn.human .content code {
    background: var(--human-code-bg);
}
/* Reset inline code styling inside code blocks */
pre.code-block code {
    background: transparent;
    padding: 0;
    border-radius: 0;
    font-size: inherit;
}

/* Code blocks */
.code-block {
    border-radius: 0.25rem;
    padding: 0.625rem 0.75rem;
    margin: 0.5rem 0;
    overflow-x: auto;
    font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
    font-size: 0.85em;
    line-height: 1.4;
}
.code-block pre {
    margin: 0;
    background: transparent;
    border: none;
    padding: 0;
}
pre.code-block {
    background: var(--code-bg);
    border: var(--code-border);
    color: var(--code-text-color);
}

/* Theme-aware syntax highlighting visibility */
/* Default: dark themes show dark syntax, hide light syntax.
   Light themes override this via generated CSS from theme categories. */
.code-dark { display: block; }
.code-light { display: none; }

/* Tool calls */
.tool-bubble {
    max-width: 80%;
    margin: 0.75rem auto;
    background: var(--tool-bubble-bg);
    border: var(--tool-bubble-border);
    border-radius: 0.75rem;
    padding: 0.5rem 0.875rem;
    text-align: center;
}
.tool-call {
    color: var(--tool-text-color);
    font-size: 0.85rem;
    padding: 0.125rem 0;
}
.tool-call .emoji { margin-right: 0.375rem; }
.tool-call code {
    background: var(--tool-code-bg);
    padding: 0.125rem 0.3125rem;
    border-radius: 0.1875rem;
    font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
    font-size: 0.85em;
}

/* Course correction */
.course-correction {
    margin: 1.5rem 0;
    background: var(--cc-bg);
    border: var(--cc-border);
    border-left: var(--cc-left-border);
    border-radius: 0.375rem;
    padding: 1rem 1.25rem;
}
.course-correction .cc-header {
    color: var(--cc-header-color);
    font-weight: 700;
    font-size: 0.9rem;
    margin-bottom: 0.5rem;
}
.course-correction .cc-topic {
    color: var(--cc-topic-color);
    font-weight: 600;
    font-size: 1rem;
    margin-bottom: 0.75rem;
}
.course-correction .cc-body {
    color: var(--cc-body-color);
    font-size: 0.9rem;
    line-height: 1.6;
}
.course-correction .cc-body p { margin-bottom: 0.5em; }
.course-correction .cc-body p:last-child { margin-bottom: 0; }
.course-correction .cc-body code {
    background: var(--cc-code-bg);
    padding: 0.125rem 0.3125rem;
    border-radius: 0.1875rem;
    font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
    font-size: 0.85em;
}

/* Continued session divider */
.continued {
    display: flex;
    align-items: center;
    margin: 2rem 0;
    color: var(--continued-color);
    font-size: 0.85rem;
    font-weight: 600;
}
.continued::before, .continued::after {
    content: '';
    flex: 1;
    height: 0.0625rem;
    background: var(--continued-line);
}
.continued .divider-text {
    padding: 0 1rem;
    text-align: center;
}
.continued .continued-date {
    font-weight: 400;
}

/* Responsive */
@media (max-width: 48rem) {
    .header { padding: 1rem 1.25rem 0.5rem; }
    .meta-bar { flex-direction: column; padding: 0.5rem 1.25rem; }
    .meta-bar .meta span { display: block; margin: 0.25rem 0; }
    .meta-bar .meta .sep { display: none; }
    .theme-picker { margin-top: 0.25rem; }
    .bubble { max-width: 80%; }
    .tool-bubble { max-width: 90%; }
}
@media (max-width: 30rem) {
    .bubble { max-width: 90%; }
    .tool-bubble { max-width: 95%; }
    .chat { padding: 1rem 0.75rem; }
}
@media (max-width: 64rem) {
    .meta-bar {
        transition: padding 0.2s ease, gap 0.2s ease;
    }
    .meta-bar.scrolled {
        padding: 0.2rem 1.5rem;
    }
    .meta-bar.scrolled .meta { font-size: 0.75rem; }
    .meta-bar.scrolled .meta span { margin: 0 0.25rem; }
    .meta-bar.scrolled .theme-buttons { gap: 0.125rem; padding: 0.125rem; }
    .meta-bar.scrolled .theme-btn { padding: 0.15rem 0.5rem; font-size: 0.625rem; }
}
"#;

const SCROLL_SCRIPT: &str = r#"<script>
(function(){
  var bar=document.querySelector('.meta-bar');
  if(!bar)return;
  function update(){bar.classList.toggle('scrolled',window.scrollY>40);}
  window.addEventListener('scroll',update,{passive:true});
})();
</script>
"#;
