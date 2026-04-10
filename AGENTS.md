# AGENTS.md

This file provides guidance to AI coding agents working in this repository. `CLAUDE.md` is a symlink to this file.

## What This Project Is

**session-log-viewer** is a Rust CLI tool that parses `.chat.md` files (Magaran format) and renders them as styled HTML in the browser. The binary is called `view-session`.

## Format Specification

The Magaran chat log format is defined in `specification/`. The current version is `magaran/v0.1.0`. Always refer to `specification/current-version.md` (symlink to the latest spec) when working on parser or renderer code.

Key structural elements of the format:
- Version identifier: `<!-- magaran/v0.1.0 -->` on line 1
- Session blocks: 70 `=` delimited, with metadata (date, branch, project, participants)
- Human turns: `## <username>`
- Agent turns: `**** <agent name>🤖 ****`
- Tool calls: `> <emoji> <description>` (flush left, max 4 per turn)
- Course corrections: 70 `=` delimited, centered `COURSE CORRECTION:` header, placed before the relevant exchange
- Continued sessions: short (centered) or long (left-aligned) formats
- Escaping: `<`/`>` always HTML-escaped in content; `<!-- Literal magic wand 🪄 -->` / `<!-- 🪄 -->` for structural collisions
- Content indentation: one tab character per line (structural, stripped by parser)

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

- **Parser** — reads `.chat.md` files and produces a structured AST according to the Magaran spec
- **Renderer** — transforms the AST into styled HTML
- **CLI** — handles argument parsing, writes HTML to a temp file, opens the default browser

## Conventions

- **Tests are mandatory** — every parser feature must have corresponding test cases that validate against the spec. Include edge cases for escaping, literal blocks, and structural collisions.
- **Spec is the source of truth** — if the code and the spec disagree, the spec wins. Update the code, not the spec (unless the spec has a bug, in which case discuss with the user first).
- **Backwards compatibility** — the parser should handle all supported format versions. When a new spec version is added, older versions must still parse correctly.
- **Static linking** — the release binary must be statically linked for portability. No runtime dependencies.
- **No intermediate files** — the tool writes only a temp file for the browser. No other output files unless explicitly requested via CLI flags.

## Branch and Release Workflow

- Create a GitHub issue first, then name the branch `<issue-number>-<description>`
- Main branch is protected — merges only via PRs
- Linear history enforced — rebase strategy only
- Run `cargo test` before opening any PR

## Distribution

- Pre-built statically linked binaries are published as **GitHub Releases** (attached to tagged releases)
- Users with Rust can also install from source via `cargo install --path .` or `cargo install --git`
- No package registry publishing (npm, crates.io, etc.) — GitHub Releases is the sole distribution channel
