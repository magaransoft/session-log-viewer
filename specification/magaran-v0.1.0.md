# Magaran Chat Log Format — v0.1.0

**Status:** Draft

See [ABOUT.md](ABOUT.md) for format purpose, design goals, and versioning conventions.

---

## 1. Version Identifier

The first line of every file **must** be an HTML comment identifying the format and version:

```
<!-- magaran/v0.1.0 -->
```

- `magaran` identifies the format family.
- The version follows [Semantic Versioning](https://semver.org/) (MAJOR.MINOR.PATCH).
- Parsers read this line first to determine how to interpret the rest of the file.
- Other format families (from other teams/tools) would use a different prefix (e.g., `<!-- acme/v1.0.0 -->`).

---

## 2. Session Block

Immediately after the version identifier, a session block provides metadata about the session. It is delimited by lines of exactly 70 `=` characters:

```
======================================================================
# Session: <descriptive title>
- Date: YYYY-MM-DD HH:MM TZ
- Branch: `<branch-name>`
- Project: <project-name>
- Participants: <Full Name> (<username>), <Agent Name>🤖
======================================================================
```

### Rules

- The opening and closing delimiter lines must be **exactly 70** `=` characters, no more, no less.
- The first line after the opening delimiter must start with `# Session:` followed by a descriptive title.
- Metadata fields are listed as `- Key: value`, one per line.
- **Date** must include time to the minute and the local system timezone offset (e.g., `2026-04-10 14:32 -05:00`).
- **Branch** is wrapped in backticks.
- **Project** is the project name the session pertains to.
- **Participants** lists all participants in the order they first appear in the transcript. Human participants use the format `Full Name (username)`. AI agent participants append the 🤖 emoji to their name (e.g., `Sylas🤖`).

### Parser Identification

The parser identifies this as a session block by finding `# Session:` as the first line after a 70 `=` delimiter.

---

## 3. Conversation Turns

After the session block, the conversation is recorded as a sequence of turns.

### Turn Headers

Human and agent turns use different header styles:

- **Human turns** use a level-2 markdown heading: `## <username>`
- **Agent turns** use bold-italic wrapping: `**** <agent name>🤖 ****`

```
## NovaMage
**** Sylas🤖 ****
```

- AI agent names always include the 🤖 emoji.
- Turn headers are the **only** structural delimiters between turns. There are no horizontal rules (`---`) or other separators.
- The parser uses the participant list from the session metadata to identify valid turn headers and their type (human vs agent).
- If `****` appears literally at the start of a line in participant content, it must be wrapped in a literal content block (see Section 7).

### Turn Content

All content within a turn is **indented with one tab character**:

```
## NovaMage
	Hello Sylas. Can you check the deployment scripts?

**** Sylas🤖 ****
	Sure, I'll take a look at the deployment folder.
```

- The leading tab is structural — the parser strips it to recover the original content.
- If the original content itself contains tabs (e.g., in code), those appear **in addition to** the structural tab.
- Blank lines within a turn's content are permitted and are part of that turn's content.

---

## 4. Tool Call Blocks

When an AI agent uses tools (reading files, searching, running commands, etc.), these are recorded as special lines within the agent's turn, **flush left** (no tab indentation):

```
**** Sylas🤖 ****
> 🔍 Searched starlight project for `id_rsa` — zero matches
> 📖 Checked git history — added in commit `64633e0`

	No file in the repository references `id_rsa` by name.
```

### Format

Each tool call line follows the strict format:

```
> <emoji> <description>
```

Where:
- `>` is the first character of the line.
- Followed by a single space.
- Followed by exactly **one** emoji representing the type of tool used.
- Followed by a single space.
- Followed by a plain-text description of the tool call, all on a single line.

### Rules

- Each distinct tool invocation gets its own line.
- If 5 or more tools were called, the logging agent **must** summarize them into 4 or fewer lines.
- The emoji is chosen by the logging agent based on what best represents the tool. There is no fixed emoji-to-tool mapping; common choices include:
  - 🔍 Search/grep
  - 📖 Read file
  - ✏️ Edit/write file
  - 🏗️ Build/compile
  - 🧪 Run tests
  - 💻 Shell command
  - 🔧 Configuration/utility
  - 💬 Communication (PR comments, etc.)
  - 🌐 Web fetch
- The `>` character at the start of a line is **reserved** for tool call blocks (and potential future spec extensions). Any `>` appearing in participant content must be escaped (see Section 7).

---

## 5. Course Correction Blocks

Course corrections are editorial annotations inserted by the logging agent to highlight moments where the human corrected the agent's approach. They are placed **before** the transcript exchange they describe, serving as a "heads-up" to the reader.

### Format

```
======================================================================
                         COURSE CORRECTION:
                      <topic description>
======================================================================
<summary of what went wrong and what was corrected>

**Why this matters:** <explanation of broader significance>

======================================================================
```

### Rules

- Delimited by lines of exactly 70 `=` characters.
- The block has **three** delimiter lines: opening, middle (separating header from body), and closing.
- The header section contains `COURSE CORRECTION:` on the first line and the topic on the second line, both **centered** within the 70-character width. Centering is calculated as `(70 - line_length) / 2` spaces of left padding.
- The body section contains a summary paragraph followed by a `**Why this matters:**` line.
- A **blank line** must appear before the closing delimiter to prevent markdown setext heading interpretation.
- Course corrections are not part of any turn — they sit between turns.

### Parser Identification

The parser identifies this as a course correction by finding centered `COURSE CORRECTION:` as the first line after a 70 `=` delimiter.

---

## 6. Continued Sessions

When a new session is appended to an existing file (same branch, different time), a continued session block marks the boundary. Two formats exist depending on whether metadata has changed.

### Short Format (metadata unchanged except date)

Used when all metadata (branch, project, participants) remains the same — only the date changes. Content is **centered**:

```
======================================================================
              Continued session: <title>
                 Date: YYYY-MM-DD HH:MM TZ
======================================================================
```

The parser inherits all other metadata from the previous session block.

### Long Format (metadata changed)

Used when any metadata besides the date has changed (different participants, project, etc.). Content is **left-aligned**:

```
======================================================================
# Continued session: <title>
- Date: YYYY-MM-DD HH:MM TZ
- Branch: `<branch-name>`
- Project: <project-name>
- Participants: <Full Name> (<username>), <Agent Name>🤖
======================================================================
```

### Parser Identification

- Centered `Continued session:` → short format
- `# Continued session:` → long format

---

## 7. Escaping Rules

### HTML Entity Escaping

All `<` and `>` characters appearing in participant content (both human and agent messages) are **always** escaped to their HTML entities:

- `<` → `&lt;`
- `>` → `&gt;`

This prevents collisions with:
- The version identifier (`<!-- magaran/v0.1.0 -->`)
- Literal content markers
- Tool call lines (which start with `>`)

The `=` character is **not** escaped. The 70 `=` delimiter is specific enough (exactly 70 `=` on a line by itself) that collisions are extremely unlikely.

### Literal Content Blocks (The Magic Wand)

For any content that would structurally confuse the parser (e.g., a line matching `## <participant name>`, `**** <agent>🤖 ****`, or a line of exactly 70 `=` characters), the content is wrapped in the magic wand markers:

```
<!-- Literal magic wand 🪄 -->
## NovaMage
This looks like a turn boundary but is actually quoted content.
**** Sylas🤖 ****
This looks like an agent header but is actually content.
======================================================================
This looks like a delimiter but is actually content.
<!-- 🪄 -->
```

- Everything between `<!-- Literal magic wand 🪄 -->` and `<!-- 🪄 -->` is treated as raw content belonging to the current turn. No parsing of turn boundaries, tool calls, or delimiters occurs within.
- These markers are HTML comments, invisible when rendered as markdown.
- If a participant literally writes `<!-- Literal magic wand 🪄 -->` or `<!-- 🪄 -->`, the `<` and `>` are already escaped to HTML entities by Rule 7.1, so no collision is possible.

---

## 8. Email Redaction

Email addresses appearing in content must be replaced with `<EMAIL>`. Since `<` and `>` in content are always HTML-escaped, this appears in the file as `&lt;EMAIL&gt;`.

---

## 9. Complete Example

```
<!-- magaran/v0.1.0 -->
======================================================================
# Session: Replace gnome-keyring with KeepassXC
- Date: 2026-04-09 10:00 -05:00
- Branch: `9-replace-gnome-keyring-with-keepassxc`
- Project: home-sandbox
- Participants: Angel Blanco (NovaMage), Sylas🤖
======================================================================

## NovaMage
	reacquire project context, and gitignore the equinox project

**** Sylas🤖 ****
> 📖 Read AGENTS.md and .gitignore

	Added `equinox/` to `.gitignore`.

## NovaMage
	core.editor should be vim

**** Sylas🤖 ****
> ✏️ Updated .gitconfig

	Added `[core] editor = vim` to `.gitconfig`.

======================================================================
                         COURSE CORRECTION:
                        Resolving threads
======================================================================
The agent replied to Copilot's PR comments but did not mark them as
resolved. Replying is NOT the same as resolving — the GraphQL
resolveReviewThread mutation must be called separately.

**Why this matters:** PRs cannot be merged until all conversations
are resolved. Unresolved threads block the merge.

======================================================================

## NovaMage
	You replied to comments, but I do not see them marked as resolved.

**** Sylas🤖 ****
> 🔧 Used GraphQL resolveReviewThread mutation to resolve threads

	Realized replying doesn't resolve threads.

======================================================================
              Continued session: Resuming after lunch
                 Date: 2026-04-09 16:45 -05:00
======================================================================

## NovaMage
	Alright, let's continue where we left off.
```

---

## 10. Grammar Summary

For parser implementors, the file structure can be summarized as:

```
FILE            = VERSION_LINE SESSION_BLOCK CONTENT*
VERSION_LINE    = "<!-- magaran/" SEMVER " -->"
SESSION_BLOCK   = DELIM_70 SESSION_HEADER METADATA+ DELIM_70
CONTENT         = HUMAN_TURN | AGENT_TURN | COURSE_CORRECTION | CONTINUED_SESSION
HUMAN_TURN      = "## " PARTICIPANT_NAME NEWLINE TAB_CONTENT+
AGENT_TURN      = "**** " AGENT_NAME "🤖 ****" NEWLINE (TOOL_BLOCK)? TAB_CONTENT*
TOOL_BLOCK      = ("> " EMOJI " " DESCRIPTION NEWLINE)+
COURSE_CORRECTION = DELIM_70 CENTERED_HEADER DELIM_70 BODY BLANK_LINE DELIM_70
CONTINUED_SESSION = DELIM_70 (SHORT_CONTINUED | LONG_CONTINUED) DELIM_70
DELIM_70        = "=" x 70
TAB_CONTENT     = TAB CHAR* NEWLINE
LITERAL_BLOCK   = "<!-- Literal magic wand 🪄 -->" RAW_LINES "<!-- 🪄 -->"
```
