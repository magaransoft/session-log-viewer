<!-- magaran/v0.1.0 -->

======================================================================
# Session: Serena On-Demand and New Project Docs

- Date: 2026-04-07 09:00 -05:00
- Branch: `3-serena-on-demand-and-new-project-docs`
- Project: home-sandbox
- Participants: Angel Blanco (NovaMage), Sylas🤖
======================================================================

## NovaMage

	There's something I forgot that should have done on that branch though. Whenever we clone a new project, we must remember to set up serena for any projects living in that repo. This needs to be documented.

**** Sylas🤖 ****

	Updated AGENTS.md: expanded the "When adding a new project" section into a complete checklist (gitignore, serena init, MCP registration, bloop, semanticdb, commit config) and added a cross-reference from the conventions section.

## NovaMage

	Ok so, there's a file in the mounted folder, called statusline-gauges.sh. I was told to prompt you to "implement statusline-gauges at download", but I'm not even sure what that means xD Can you explain before you implement?

**** Sylas🤖 ****

	Explained it's a Claude Code status line script that shows rate limit gauges (7d/5h usage with colored progress bars and reset countdowns). "Implement at download" means copy it and configure Claude Code to use it. User approved, installed to `~/.claude/scripts/statusline-gauges.sh` and configured via statusline-setup agent.

## NovaMage

	Give me the fields of the User case class in phoenix once again

**** Sylas🤖 ****

	Used Serena `find_symbol` to retrieve all 19 fields of the User case class plus the authenticate method.

## NovaMage

	Let's find usages of the deleted field

**** Sylas🤖 ****

	Used Serena `find_referencing_symbols` — found 4 references (UserService.addUser, UserWriteRepository.createRoot, UserWriteRepository.createMaintenance, GroupService.createGroup), all setting `deleted = false` during user creation.

## NovaMage

	I sense a small delay when you call serena, any particular reason for this?

**** Sylas🤖 ****

	Explained the LSP round-trip overhead: symbol lookup → textDocument/references → Metals index query → response formatting. ~10x slower than Grep but semantically precise.

## NovaMage

	Can you check how are our resources doing?

**** Sylas🤖 ****

	Checked system resources. 7 Serena servers consumed ~13.4 GB RAM (Metals/Bloop: 6 GB, Serena Python: 7 GB). System had 26 GB total, 13 GB used.

## NovaMage

	Let's benchmark a symbol resolution vs grep. Let's use the `authenticate` method of `User`

**** Sylas🤖 ****

	Ran both in parallel. Grep: 443ms, 16 results (noisy). Serena: ~5-6s, 4 exact references (precise).

======================================================================
                  COURSE CORRECTION: Tool selection autonomy
======================================================================

The user wants the agent to autonomously choose the best tool (Grep vs Serena) based on the task: "I want you to take notes then. I want you to smartly use the best tool for the job, according to the task you're doing. I'll leave the decision on you."

**Why this matters:** User trusts the agent to make tool selection decisions rather than always defaulting to one approach.

======================================================================

## NovaMage

	I want you to take notes then. I want you to smartly use the best tool for the job, according to the task you're doing. I'll leave the decision on you.

**** Sylas🤖 ****

	Saved feedback memory: use Grep for speed/unique names, Serena for precision/common names. Agent decides autonomously.

## NovaMage

	I just read on reddit that Serena is kinda obsolete now as Claude rolled out LSP support. Is that true?

**** Sylas🤖 ****

	Researched: Claude Code has native LSP since v2.0.74. Supports 12 languages natively but NOT Scala or Vue. Parked the investigation.

## NovaMage

	Let's try something. Let's disable all serena servers except phoenix. Then I'll come back to re-run the benchmark.

**** Sylas🤖 ****

	Removed 6 servers, kept phoenix. After restart: memory dropped from 13.4 GB to 1.8 GB, 21 GB free. Serena response time unchanged.

======================================================================
                  COURSE CORRECTION: On-demand Serena
======================================================================

The user decided all Serena servers should be deregistered by default: "Let's deregister all of them by default. I'll manually prompt you to activate serena for specific things when I'm going to work on them." Registration commands saved to `~/.claude/serena-servers.sh` for quick re-activation.

**Why this matters:** 1.8 GB per project is fine, but 13.4 GB for all 7 is wasteful when typically only working on 1-2 projects per session.

======================================================================

## NovaMage

	Let's deregister all of them by default. I'll manually prompt you to activate serena for specific things when I'm going to work on them.

**** Sylas🤖 ****

	Removed all Serena servers. Saved registration commands to `~/.claude/serena-servers.sh` for quick re-activation on demand.

                        --- 2026-04-08 ---

## NovaMage

	Hello Sylas, I want you to set up the .lsp.json file for the phoenix/api project folder so that I can use Claude's native LSP capabilities there.

**** Sylas🤖 ****

	Checked the phoenix/api project (Scala, build.sbt). Found Metals binary at `/home/novamage/.local/share/coursier/bin/metals`. Created `.lsp.json` in the project root with Metals config for `.scala`, `.sbt`, `.sc` extensions.

## NovaMage

	Can we set it up in such a way that LSP works even if I work from the home folder?

**** Sylas🤖 ****

	Explained that LSP plugins are global (`~/.claude/plugins/`), so they should work regardless of launch directory. The `.lsp.json` format has a `workspaceFolder` field. However, raised two concerns: (1) official plugins are just empty folders with hardcoded LSP logic — unclear if Claude Code reads `.lsp.json` from custom plugin directories, (2) a fixed `workspaceFolder` would only serve one project.

## NovaMage

	Yes, let's try to see what we can get.

**** Sylas🤖 ****

	Removed the `.lsp.json` from project root. Created `~/.claude/plugins/metals-lsp/` with a `.lsp.json` (Metals config with `workspaceFolder: /home/novamage/phoenix/api`) and a `plugin.json` manifest. Asked user to restart and test.

## NovaMage

	I don't see metals anywhere. Do you have any way to check if you have the tool?

**** Sylas🤖 ****

> 🔍 Ran ToolSearch for "lsp metals scala" and "lsp diagnostics" — no matches

	Confirmed the custom plugin approach doesn't work. Claude Code only recognizes hardcoded official plugin names internally.

## NovaMage

	The problem is (and this makes me very sad) the official Claude Code doesn't have support for Scala, and that's literally the main backend language at my company :(

**** Sylas🤖 ****

	Acknowledged the gap. Offered two paths: (1) file a feature request on anthropics/claude-code, or (2) set up Serena MCP plugin as a workaround. Noted Java and Kotlin are already supported so adding Metals shouldn't be a huge lift.

## NovaMage

	Please help me with that (the feature request). Please pitch my case in the best way possible.

**** Sylas🤖 ****

> 🔍 Searched existing issues — found 3 prior requests (#24735, #24734, #16663), all auto-closed

	Drafted a focused feature request with sections: Summary, Existing workarounds fall short, The ask is small, Prior issues, Environment.

======================================================================
                  COURSE CORRECTION: Feature request refinement
======================================================================

The user carefully shaped the feature request through several iterations:
- "Add a point saying that existing solutions such as Serena solve the problem but performance is not ideal."
- "The 'Why this matters' section is not necessary. We're talking about people who know what an LSP is and why it's useful."
- "We benchmarked grep vs Serena. Grep was 10x faster. I want you to use this fact where you mention 'the MCP indirection adds overhead.'"
- "Make 'an order of magnitude slower' bold."

**Why this matters:** User carefully shaped the feature request to be concise, evidence-backed, and audience-appropriate — removing sections that explain obvious things to LSP-aware readers, and adding concrete benchmark data.

======================================================================

## NovaMage

	I want you to add a point saying that existing solutions such as Serena solve the problem but performance is not ideal. That's the reason Serena is just not enough for me right now.

**** Sylas🤖 ****

	Added "Existing workarounds fall short" section mentioning Serena's MCP overhead.

## NovaMage

	The "Why this matters" section is not necessary. We're talking about people who know what an LSP is and why it's useful.

**** Sylas🤖 ****

	Removed the section — leaner and more direct.

## NovaMage

	Earlier in a session, we benchmarked grep vs Serena. Grep was 10x faster. I want you to use this fact where you mention "the MCP indirection adds overhead."

**** Sylas🤖 ****

	Updated to: "Serena's MCP-based lookups were **an order of magnitude slower** than plain `grep`."

## NovaMage

	Make "an order of magnitude slower" bold.

**** Sylas🤖 ****

	Applied bold formatting.

## NovaMage

	Looks good to go.

**** Sylas🤖 ****

	Attempted `gh issue create` — failed with permission error (token lacks issue creation scope on anthropic's repo). Suggested manual submission or re-auth. User asked to write it to `/mnt/hgfs/mounted-folder/` instead.

======================================================================
                  COURSE CORRECTION: Mounted folder path
======================================================================

The agent wrote to the wrong path. The user corrected: "Lol, I think I may have expressed myself poorly. I meant /mnt/hgfs/mounted-folder/"

**Why this matters:** Reinforces the established pattern that mounted folder means `/mnt/hgfs/mounted-folder/`.

======================================================================

## NovaMage

	Lol, I think I may have expressed myself poorly. I meant /mnt/hgfs/mounted-folder/

**** Sylas🤖 ****

	Wrote to correct path, cleaned up accidental `~/mounted/` directory.

## NovaMage

	Please clean everything in the mounted folder.

**** Sylas🤖 ****

	Listed 3 files (scala-metals-lsp-feature-request.txt, statusline-gauges.sh, temp.txt). Confirmed with user before deleting.

## NovaMage

	Yes, I've already posted it, go check it out! :D

**** Sylas🤖 ****

	Cleaned mounted folder. Found the issue: anthropics/claude-code#45132, tagged `enhancement` + `area:lsp`.

## NovaMage

	Worse case, we'll be persistent and open it again. They can't just ignore me forever (I hope, lol)

**** Sylas🤖 ****

	Agreed — the prior requests were weak one-liners or overly broad. This one is focused and evidence-based.

## NovaMage

	Ok, let's clear all of our futile stuff from before trying to get the LSP to work.

**** Sylas🤖 ****

	Removed `/home/novamage/phoenix/api/.lsp.json` and `~/.claude/plugins/metals-lsp/` directory. All cleanup done.

## NovaMage

	I want to log the session here. I want you to also make special notes, both in AGENTS.md as well as in the logged session's agent-notes, about the current status of Scala LSP and Claude, including the issue I opened and the things we attempted.
