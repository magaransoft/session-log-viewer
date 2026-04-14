# Magaran Chat Log Format

> **⚠️ Draft Specification** — The Magaran format is pre-v1.0.0 and subject to breaking changes between versions. Do not depend on format stability until v1.0.0 is released.

## Purpose

The Magaran chat log format (`.chat.md`) is a structured markdown-compatible format for recording session transcripts between humans and AI agents.

## Design Goals

- **Plain-text readability** — files should be pleasant to read in any text editor, even without a markdown renderer.
- **Markdown compatibility** — files render cleanly when opened in markdown viewers (GitHub, VS Code, etc.).
- **Unambiguous parsing** — the format avoids structural ambiguity so that tools like session-log-viewer can always transform it into HTML successfully.
- **Versioned evolution** — each file declares its format version, allowing the spec to evolve while maintaining backwards compatibility.
- **Presentation-ready** — designed for knowledge sharing and teaching, not just archival. Course corrections, tool call annotations, and visual structure make transcripts useful for presentations and team training.

## File Extension

All files conforming to this specification family use the `.chat.md` extension.

## Versioning

Each file's first line declares its format version as an HTML comment:

```
<!-- magaran/v0.1.0 -->
```

- `magaran` identifies the format family. Other teams or tools may define their own format families with different prefixes.
- Versions follow [Semantic Versioning](https://semver.org/) (MAJOR.MINOR.PATCH).
- Each version has its own specification file in this directory (e.g., `magaran-v0.1.0.md`).
- `current-version.md` is a symlink to the latest version's specification.
- Parsers read the first line to determine which specification governs the rest of the file.
- New versions should aim for backwards compatibility. Older files remain valid and parseable by newer tools.

## Specification Files

| File | Description |
|---|---|
| `ABOUT.md` | This file — format purpose and conventions |
| `current-version.md` | Symlink to the latest specification |
| `magaran-v0.1.0.md` | Specification for v0.1.0 |
