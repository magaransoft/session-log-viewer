//! Theme definitions for the HTML renderer.
//!
//! Each theme is a set of CSS custom properties. The renderer embeds all themes
//! in the HTML and uses a JS-powered dropdown to switch between them.

/// A named color theme consisting of CSS custom property declarations.
pub struct Theme {
    /// Display name shown in the theme selector (e.g., `"Midnight"`).
    pub name: &'static str,
    /// Category for grouping in the selector (e.g., `"Dark"`, `"Light"`).
    pub category: &'static str,
    /// Raw CSS custom property declarations (the contents of a CSS rule block).
    pub css_vars: &'static str,
}

/// Returns all available themes.
pub fn all_themes() -> Vec<Theme> {
    vec![
        Theme {
            name: "Midnight",
            category: "Dark",
            css_vars: r#"
                --body-bg: #2c2f33;
                --body-bg-image: radial-gradient(circle at 25% 25%, rgba(114, 137, 218, 0.03) 0%, transparent 50%),
                    radial-gradient(circle at 75% 75%, rgba(114, 137, 218, 0.03) 0%, transparent 50%),
                    linear-gradient(45deg, #2a2d31 25%, transparent 25%, transparent 75%, #2a2d31 75%),
                    linear-gradient(45deg, #2a2d31 25%, transparent 25%, transparent 75%, #2a2d31 75%);
                --body-bg-size: 100% 100%, 100% 100%, 1.5rem 1.5rem, 1.5rem 1.5rem;
                --body-bg-position: 0 0, 0 0, 0 0, 0.75rem 0.75rem;
                --chat-bg: #36393f;
                --chat-shadow: 0 0 2rem rgba(0, 0, 0, 0.3);
                --text-color: #dcddde;

                --header-bg: #2f3136;
                --header-title-color: #ffffff;
                --meta-bar-bg: #2f3136;
                --meta-bar-border: 0.125rem solid #7289da;
                --meta-bar-shadow: 0 0.25rem 0.75rem rgba(0, 0, 0, 0.4);
                --meta-text-color: #b9bbbe;
                --meta-code-bg: #202225;
                --meta-code-color: #dcddde;

                --human-bubble-bg: linear-gradient(135deg, #4a3f8a, #2b5278);
                --human-bubble-color: #ffffff;
                --human-speaker-color: #7dd3fc;
                --human-code-bg: rgba(255, 255, 255, 0.1);

                --agent-bubble-bg: #2f3136;
                --agent-bubble-color: #dcddde;
                --agent-bubble-border: 0.0625rem solid #40444b;
                --agent-speaker-color: #7289da;

                --tool-bubble-bg: #1a3a4a;
                --tool-bubble-border: 0.0625rem solid #1d4e5e;
                --tool-text-color: #72c4d0;
                --tool-code-bg: rgba(0, 0, 0, 0.3);

                --cc-bg: rgba(210, 153, 34, 0.12);
                --cc-border: 0.0625rem solid rgba(210, 153, 34, 0.3);
                --cc-left-border: 0.25rem solid #c0392b;
                --cc-header-color: #d29922;
                --cc-topic-color: #e0a832;
                --cc-body-color: #b9bbbe;
                --cc-why-color: #dcddde;
                --cc-why-strong-color: #e0a832;
                --cc-code-bg: #202225;

                --continued-color: #72767d;
                --continued-line: #40444b;

                --code-bg: #202225;
                --code-border: 0.0625rem solid #40444b;
                --code-text-color: #b9bbbe;

                --select-bg: #202225;
                --select-color: #b9bbbe;
                --select-border: 0.0625rem solid #40444b;
            "#,
        },
        Theme {
            name: "Daylight",
            category: "Light",
            css_vars: r#"
                --body-bg: #e8dfd2;
                --body-bg-image: linear-gradient(0deg, rgba(180, 140, 90, 0.06) 1px, transparent 1px),
                    linear-gradient(90deg, rgba(180, 140, 90, 0.06) 1px, transparent 1px);
                --body-bg-size: 1.25rem 1.25rem;
                --body-bg-position: 0 0;
                --chat-bg: #f5f0e8;
                --chat-shadow: 0 0 2rem rgba(120, 80, 30, 0.15);
                --text-color: #3b2f2f;

                --header-bg: linear-gradient(180deg, #d4a76a, #c4915a);
                --header-title-color: #fff8ee;
                --meta-bar-bg: #c4915a;
                --meta-bar-border: 0.125rem solid #a87843;
                --meta-bar-shadow: 0 0.25rem 0.75rem rgba(120, 80, 30, 0.3);
                --meta-text-color: #fff8ee;
                --meta-code-bg: rgba(0, 0, 0, 0.15);
                --meta-code-color: #ffffff;

                --human-bubble-bg: linear-gradient(135deg, #e6c99e, #f0dbb5);
                --human-bubble-color: #3b1f0a;
                --human-speaker-color: #5c2e00;
                --human-code-bg: rgba(0, 0, 0, 0.1);

                --agent-bubble-bg: #ffffff;
                --agent-bubble-color: #3b2f2f;
                --agent-bubble-border: 0.0625rem solid #e0d3c1;
                --agent-speaker-color: #8b6914;

                --tool-bubble-bg: #faf0e0;
                --tool-bubble-border: 0.0625rem solid #e0d3c1;
                --tool-text-color: #8b6914;
                --tool-code-bg: rgba(0, 0, 0, 0.06);

                --cc-bg: #fff3d4;
                --cc-border: 0.0625rem solid #f0d090;
                --cc-left-border: 0.25rem solid #b83d2e;
                --cc-header-color: #b45309;
                --cc-topic-color: #92400e;
                --cc-body-color: #5c3a1e;
                --cc-why-color: #451a03;
                --cc-why-strong-color: #92400e;
                --cc-code-bg: rgba(0, 0, 0, 0.06);

                --continued-color: #a08060;
                --continued-line: #d4c4a8;

                --code-bg: #faf6f0;
                --code-border: 0.0625rem solid #e0d3c1;
                --code-text-color: #3b2f2f;

                --select-bg: #f5f0e8;
                --select-color: #3b2f2f;
                --select-border: 0.0625rem solid #d4c4a8;
            "#,
        },
    ]
}

/// Generate the CSS that uses custom properties, plus the theme definitions.
/// Generates CSS that defines `:root` defaults and `[data-theme="..."]` overrides
/// for each theme's custom properties.
pub fn generate_theme_css(themes: &[Theme]) -> String {
    let mut css = String::new();

    if themes.is_empty() {
        return css;
    }

    // Default theme (first one)
    css.push_str(&format!(":root {{\n{}\n}}\n\n", themes[0].css_vars));

    // Each theme as a data-theme attribute
    for theme in themes {
        let slug = theme.name.to_lowercase().replace(' ', "-");
        css.push_str(&format!(
            "[data-theme=\"{}\"] {{\n{}\n}}\n\n",
            slug, theme.css_vars
        ));
    }

    css
}

/// Generates CSS rules that toggle syntax highlighting variants (dark/light)
/// based on each theme's category. Dark themes show `.code-dark`, light themes
/// show `.code-light`.
pub fn generate_syntax_highlight_css(themes: &[Theme]) -> String {
    let mut css = String::new();
    for theme in themes {
        if theme.category == "Light" {
            let slug = theme.name.to_lowercase().replace(' ', "-");
            css.push_str(&format!(
                "[data-theme=\"{}\"] .code-dark {{ display: none; }}\n\
                 [data-theme=\"{}\"] .code-light {{ display: block; }}\n",
                slug, slug
            ));
        }
    }
    css
}

/// Generate the theme selector HTML (dropdown).
/// Generates the HTML `<select>` dropdown for the theme picker, with options
/// grouped by category.
// Note: theme names/categories are not HTML-escaped here because they are
// hardcoded &'static str literals, not user input. Only user-facing content
// (parsed from chat logs) is escaped.
pub fn generate_theme_selector_html(themes: &[Theme]) -> String {
    let mut html = String::from(
        r#"<select id="theme-selector" aria-label="Select theme" onchange="document.documentElement.setAttribute('data-theme', this.value)">"#,
    );

    let mut current_category = "";
    for theme in themes {
        if theme.category != current_category {
            if !current_category.is_empty() {
                html.push_str("</optgroup>");
            }
            html.push_str(&format!(
                r#"<optgroup label="{}">"#,
                theme.category
            ));
            current_category = theme.category;
        }
        let slug = theme.name.to_lowercase().replace(' ', "-");
        html.push_str(&format!(
            r#"<option value="{}">{}</option>"#,
            slug, theme.name
        ));
    }
    if !current_category.is_empty() {
        html.push_str("</optgroup>");
    }
    html.push_str("</select>");
    html
}
