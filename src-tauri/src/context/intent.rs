use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Intent {
    DeeplyFocused,
    Debugging,
    Learning,
    Idle,
    NeedsEncouragement,
    CompletedTask,
    Frustrated,
    Chatting,
    Active,
    None,
}

impl Default for Intent {
    fn default() -> Self {
        Intent::None
    }
}
