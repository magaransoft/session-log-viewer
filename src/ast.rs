//! Data structures representing a parsed Magaran chat log.
//!
//! These types form the AST produced by the parser and consumed by the renderer.

/// A fully parsed chat log file.
#[derive(Debug, Clone)]
pub struct ChatLog {
    /// Semantic version extracted from the version line (e.g., `"0.1.0"`).
    pub version: String,
    /// Ordered sequence of sections: session metadata, turns, course corrections, etc.
    pub sections: Vec<Section>,
}

/// Metadata from a session header block.
#[derive(Debug, Clone)]
pub struct SessionMeta {
    pub title: String,
    pub date: String,
    pub branch: String,
    pub project: String,
    pub participants: Vec<Participant>,
}

/// A participant in the session (human or agent).
#[derive(Debug, Clone)]
pub struct Participant {
    /// Full display name as it appears in the Participants metadata
    /// (e.g., `"Angel Blanco (NovaMage)"` or `"Sylas🤖"`).
    pub display_name: String,
    /// Whether this participant is an AI agent (determined by presence of 🤖).
    pub is_agent: bool,
}

impl Participant {
    /// Returns the short name used in turn headers.
    ///
    /// For humans, extracts the username from parentheses:
    /// `"Angel Blanco (NovaMage)"` → `"NovaMage"`.
    /// For agents, returns the full display name: `"Sylas🤖"`.
    pub fn turn_header_name(&self) -> &str {
        if self.is_agent {
            &self.display_name
        } else {
            if let Some(start) = self.display_name.rfind('(') {
                if let Some(end) = self.display_name.rfind(')') {
                    return &self.display_name[start + 1..end];
                }
            }
            &self.display_name
        }
    }
}

/// A discrete section within a chat log.
#[derive(Debug, Clone)]
pub enum Section {
    /// Initial session metadata block.
    Session(SessionMeta),
    /// A human participant's turn.
    HumanTurn {
        speaker: String,
        content: String,
    },
    /// An AI agent's turn, optionally preceded by tool call annotations.
    AgentTurn {
        speaker: String,
        tool_calls: Vec<ToolCall>,
        content: String,
    },
    /// An editorial annotation highlighting a course correction.
    CourseCorrection {
        topic: String,
        body: String,
    },
    /// A boundary marking a new session segment within the same file.
    ContinuedSession(ContinuedSessionMeta),
}

/// Metadata for a continued session block.
///
/// In short format (only date changed), `branch`, `project`, and `participants`
/// are `None` and inherited from the previous session block.
#[derive(Debug, Clone)]
pub struct ContinuedSessionMeta {
    pub title: String,
    pub date: String,
    pub branch: Option<String>,
    pub project: Option<String>,
    pub participants: Option<Vec<Participant>>,
}

/// A single tool invocation recorded within an agent's turn.
#[derive(Debug, Clone)]
pub struct ToolCall {
    /// The emoji representing the tool type (e.g., `"🔍"`, `"📖"`).
    pub emoji: String,
    /// Plain-text description of what the tool did.
    pub description: String,
}
