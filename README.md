# session-log-viewer

A Rust CLI tool that transforms `.chat.md` session transcripts into styled HTML and opens them in the browser. Designed for presenting and sharing AI-agent programming sessions with teams.

## What it does

`view-session` takes a `.chat.md` file — a structured transcript of a human-agent coding session — and renders it as a polished HTML page in your default browser. No intermediate files to manage, no servers to run.

```bash
view-session my-session.chat.md
```

## The Magaran format

Session logs follow the **Magaran chat log format**, a markdown-compatible specification designed for:

- **Plain-text readability** — pleasant to read in any editor, even without rendering
- **Unambiguous parsing** — every structural element is deterministic
- **Presentation use** — course corrections, tool-call annotations, and visual structure make transcripts useful for team training

See [`specification/`](specification/) for the full format specification.

## Installation

### From pre-built binary

Download the latest release for your platform from the [releases page](https://github.com/magaransoft/session-log-viewer/releases). The binary is statically linked and portable — just place it somewhere in your `PATH`:

```bash
# Example: install to ~/.local/bin
cp view-session ~/.local/bin/
chmod +x ~/.local/bin/view-session
```

### From source

Requires [Rust](https://www.rust-lang.org/tools/install) (1.70+):

```bash
cargo install --path .
```

## Usage

```bash
# Open a session log in the browser
view-session path/to/session.chat.md
```

## Themes

Two built-in themes with a dropdown switcher:

- **Midnight** — dark theme inspired by Discord, with a diagonal checkerboard texture background
- **Daylight** — light theme inspired by Charamel, with warm caramel tones and a linen grid texture

## Project structure

```
session-log-viewer/
  .github/workflows/     # CI configuration
  specification/          # Magaran format specs (versioned)
    ABOUT.md              # Format purpose and design goals
    current-version.md    # Symlink to latest spec
    magaran-v0.1.0.md     # v0.1.0 specification
  src/
    ast.rs                # Data structures (ChatLog, Section, ToolCall, etc.)
    parser.rs             # Line-by-line state machine parser
    renderer.rs           # AST → self-contained HTML with embedded CSS/JS
    highlight.rs          # Syntax highlighting via syntect
    themes.rs             # Theme definitions (CSS custom properties)
    lib.rs                # Library crate root
    main.rs               # CLI entry point
  tests/
    fixtures/             # Real .chat.md files for integration testing
    parser_fixtures.rs    # Parser integration tests
  theme-samples/          # Static HTML mockups for visual reference
```

## License

MIT
