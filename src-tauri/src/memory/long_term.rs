use crate::personality::PersonalityProfile;
use serde::{Deserialize, Serialize};

/// Persistent facts that survive across sessions.
/// Loaded from and saved to ~/.config/ai-companion/memory.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LongTermMemory {
    pub total_sessions:  u32,
    pub total_builds:    u32,
    pub personality:     PersonalityProfile,
}

impl Default for LongTermMemory {
    fn default() -> Self {
        Self {
            total_sessions: 0,
            total_builds:   0,
            personality:    PersonalityProfile::default(),
        }
    }
}

impl LongTermMemory {
    pub fn load() -> Self {
        Self::load_from_disk().unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = self.save_to_disk();
    }

    fn config_path() -> Option<std::path::PathBuf> {
        dirs::config_dir().map(|d| d.join("ai-companion").join("memory.json"))
    }

    fn load_from_disk() -> Result<Self, Box<dyn std::error::Error>> {
        let path = Self::config_path().ok_or("no config dir")?;
        let data = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&data)?)
    }

    fn save_to_disk(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::config_path().ok_or("no config dir")?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}
