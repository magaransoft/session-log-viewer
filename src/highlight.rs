//! Syntax highlighting wrapper around syntect.
//!
//! Generates inline-styled HTML for fenced code blocks. Produces both dark and
//! light variants so the theme switcher can toggle between them with CSS.

use syntect::highlighting::ThemeSet;
use syntect::html::highlighted_html_for_string;
use syntect::parsing::SyntaxSet;

/// Holds the loaded syntax definitions and highlight themes.
pub struct Highlighter {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
}

impl Highlighter {
    /// Creates a new highlighter with syntect's bundled syntax definitions and themes.
    pub fn new() -> Self {
        Self {
            syntax_set: SyntaxSet::load_defaults_newlines(),
            theme_set: ThemeSet::load_defaults(),
        }
    }

    /// Highlights a code block, returning `(dark_html, light_html)` for theme switching.
    ///
    /// Falls back to plain escaped HTML if highlighting fails.
    pub fn highlight(&self, code: &str, language: &str) -> (String, String) {
        let syntax = self
            .syntax_set
            .find_syntax_by_token(language)
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let dark_html = highlighted_html_for_string(
            code,
            &self.syntax_set,
            syntax,
            &self.theme_set.themes["base16-ocean.dark"],
        )
        .unwrap_or_else(|_| escape_html(code));

        let light_html = highlighted_html_for_string(
            code,
            &self.syntax_set,
            syntax,
            &self.theme_set.themes["base16-ocean.light"],
        )
        .unwrap_or_else(|_| escape_html(code));

        (dark_html, light_html)
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
