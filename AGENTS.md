# AGENTS.md

## Writing Style

When writing or editing `AGENTS.md`, `CLAUDE.md`, memory files, or agent-notes, use the "caveman ultra" writing grammar defined in [`ai/caveman.md`](ai/caveman.md). Chat transcripts (`session-logs/chats/`) are not affected and should be written in normal prose.

---

Guidance for AI coding agents. `CLAUDE.md` is symlink to this file.

## What This Project Is

**session-log-viewer** — Rust CLI that parses `.chat.md` files (Magaran format) and renders styled HTML in browser. Binary: `view-session`.

## Format Specification

Magaran chat log format defined in `specification/`. Current version: `magaran/v0.1.0`. Always refer to `specification/current-version.md` (symlink to latest spec) for parser/renderer work.

Key structural elements:
- Version identifier: `<!-- magaran/v0.1.0 -->` on line 1
- Session blocks: 70 `=` delimited, with metadata (date, branch, project, participants)
- Human turns: `## <username>`
- Agent turns: `**** <agent name>🤖 ****`
- Tool calls: `> <emoji> <description>` (flush left, max 4 per turn)
- Course corrections: 70 `=` delimited, centered `COURSE CORRECTION:` header, before relevant exchange
- Continued sessions: short (centered) or long (left-aligned) formats
- Escaping: `<`/`>` HTML-escaped in normal content; raw allowed inside magic wand blocks (parser escapes automatically); `<!-- Literal magic wand 🪄 -->` / `<!-- 🪄 -->` for structural collisions and angle bracket readability
- Content indentation: one tab per line (structural, stripped by parser)
- Versioned section separators: `<---magaran/vX.Y.Z--->` (70 chars total) for forward-compatible block extensions; parser skips content from higher versions

## Build and Test

```bash
# Build
cargo build

# Run tests
cargo test

# Run the tool
cargo run -- path/to/file.chat.md
```

## Architecture

- **`ast.rs`** — data structures (`ChatLog`, `Section`, `ToolCall`, etc.)
- **`parser.rs`** — line-by-line state machine producing `ChatLog` AST
- **`renderer.rs`** — converts AST to self-contained HTML with embedded CSS/JS
- **`highlight.rs`** — syntax highlighting via syntect (dual dark/light output)
- **`themes.rs`** — theme definitions as CSS custom properties, theme selector HTML
- **`lib.rs`** — library crate root (re-exports all modules)
- **`main.rs`** — CLI entry point (read, parse, render, write temp file, open browser)

## Testing

Integration tests in `tests/parser_fixtures.rs`, run against real `.chat.md` files in `tests/fixtures/`. CI on every PR via `.github/workflows/ci.yml`.

- **Safe Rust only** — `#![forbid(unsafe_code)]` enforced on both library and binary crates.

## Conventions

- **Tests mandatory** — every parser feature needs test cases validating against spec. Include edge cases for escaping, literal blocks, structural collisions.
- **Spec is source of truth** — code/spec disagree: spec wins. Update code, not spec (unless spec has bug — discuss with user first).
- **Backwards compatibility** — parser handles all supported format versions. New spec versions must not break older ones.
- **Draft warning required (until v1.0.0)** — every new spec version file must include draft/volatility warning in its Status line (see `magaran-v0.1.0.md` for example). Remove warning + this rule once v1.0.0 released.
- **No intermediate files** — only writes temp file for browser. No other output unless CLI flags request it.

## Branch and Release Workflow

- Create GitHub issue first, branch: `<issue-number>-<description>`
- Main branch protected — merges only via PRs
- Linear history enforced — rebase only
- Run `cargo test` before opening any PR

## PR Theme Screenshots

PRs touching renderer, theme, or CSS must include updated theme screenshots in description.

### How to generate

1. Build and render demo file: `cargo run -- theme-demos/theme-demo.chat.md`
2. Screenshot each theme with headless Chrome at 1280x900:
   ```bash
   html_file=$(ls -t /tmp/view-session-*.html | head -1)
   google-chrome --headless=new --disable-gpu --password-store=basic --screenshot=theme-demos/midnight.png --window-size=1280,900 "$html_file"
   sed 's/data-theme="midnight"/data-theme="<theme-slug>"/' "$html_file" > /tmp/view-session-<theme-slug>.html
   google-chrome --headless=new --disable-gpu --password-store=basic --screenshot=theme-demos/<theme-slug>.png --window-size=1280,900 /tmp/view-session-<theme-slug>.html
   ```
3. Commit updated PNGs in `theme-demos/`. Only latest version kept — old ones overwritten.

### How to link in the PR description

Use linked images (not inline) for compact PR description:

```markdown
**Theme previews:** [Midnight](https://github.com/magaransoft/session-log-viewer/blob/<branch>/theme-demos/midnight.png) | [Daylight](https://github.com/magaransoft/session-log-viewer/blob/<branch>/theme-demos/daylight.png)
```

## Distribution

- **Build from source only** — `cargo install --path .` or `cargo install --git https://github.com/magaransoft/session-log-viewer`
- No pre-built binaries, no pkg registry. Programmer's tool — review src (even via agent) before building. Normalizing binary downloads erodes that habit.

## Guidance for Logger Implementors

**Prefer magic wand for content w/ angle brackets.** When participant content contains `<` or `>` (e.g., `/proc/<pid>/exe`, `x < 5`), wrap entire turn content in literal magic wand block + write raw chars. Parser escapes them automatically. Much more readable in plain text than `&lt;`/`&gt;` entity encoding. Only escape magic wand markers themselves if they appear literally in content — everything else written raw.

## Session Logging

**Never delegate session logging to sub-agents.** Main agent writes session logs — it's the one in the conversation w/ the user. Sub-agents lack conversation context → fabricate content. This is non-negotiable.
