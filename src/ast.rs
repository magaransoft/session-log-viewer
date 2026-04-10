/// Data structures representing a parsed Magaran chat log.

#[derive(Debug, Clone)]
pub struct ChatLog {
    pub version: String,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone)]
pub struct SessionMeta {
    pub title: String,
    pub date: String,
    pub branch: String,
    pub project: String,
    pub participants: Vec<Participant>,
}

#[derive(Debug, Clone)]
pub struct Participant {
    pub display_name: String,
    pub is_agent: bool,
}

impl Participant {
    /// Extract the short name used in turn headers.
    /// For humans: "Angel Blanco (NovaMage)" -> "NovaMage"
    /// For agents: "Sylas🤖" -> "Sylas🤖"
    pub fn turn_header_name(&self) -> &str {
        if self.is_agent {
            &self.display_name
        } else {
            // Extract username from "Full Name (username)" format
            if let Some(start) = self.display_name.rfind('(') {
                if let Some(end) = self.display_name.rfind(')') {
                    return &self.display_name[start + 1..end];
                }
            }
            &self.display_name
        }
    }
}

#[derive(Debug, Clone)]
pub enum Section {
    Session(SessionMeta),
    HumanTurn {
        speaker: String,
        content: String,
    },
    AgentTurn {
        speaker: String,
        tool_calls: Vec<ToolCall>,
        content: String,
    },
    CourseCorrection {
        topic: String,
        body: String,
    },
    ContinuedSession(ContinuedSessionMeta),
}

#[derive(Debug, Clone)]
pub struct ContinuedSessionMeta {
    pub title: String,
    pub date: String,
    pub branch: Option<String>,
    pub project: Option<String>,
    pub participants: Option<Vec<Participant>>,
}

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub emoji: String,
    pub description: String,
}
