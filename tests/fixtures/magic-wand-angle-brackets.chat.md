<!-- magaran/v0.1.0 -->
======================================================================
# Session: Magic wand angle brackets test
- Date: 2026-04-13 13:00 -04:00
- Branch: `test-branch`
- Project: secret-agent
- Participants: Angel Blanco (NovaMage), Sylas🤖
======================================================================

## NovaMage
<!-- Literal magic wand 🪄 -->
	Also, just to confirm, when you say "binary hashes", we're talking about the hash of /proc/<pid>/exe right?
<!-- 🪄 -->

**** Sylas🤖 ****
<!-- Literal magic wand 🪄 -->
	Yes, "binary hashes" = hash of `/proc/<pid>/exe` for each link. Always.
<!-- 🪄 -->

## NovaMage
<!-- Literal magic wand 🪄 -->
	Multiple angle brackets: `/proc/<pid>/exe`, `/proc/<pid>/maps`, and x < 5, y > 3.
	Also strace output: `strace -fe trace=execve 2>&1 | grep secret-tool`
<!-- 🪄 -->

**** Sylas🤖 ****
<!-- Literal magic wand 🪄 -->
	The magic wand markers must be escaped if they appear in content.
	For example, the opener looks like this: &lt;!-- Literal magic wand 🪄 --&gt;
	And the closer looks like this: &lt;!-- 🪄 --&gt;
	But raw <angle> brackets like /proc/<pid>/exe are fine.
<!-- 🪄 -->
