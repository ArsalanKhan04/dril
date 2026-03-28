use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
pub struct DrillFile {
    pub drill: Vec<Drill>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Drill {
    pub id: String,
    pub module: String,
    pub title: String,
    #[allow(dead_code)]
    pub mode: String,
    pub drill_type: String,
    pub difficulty: u8,
    #[serde(default)]
    pub setup: DrillSetup,
    pub objective: DrillObjective,
    pub success: SuccessCondition,
    #[serde(default)]
    pub hints: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DrillSetup {
    // Vim motion drill fields
    pub buffer: Option<String>,
    pub cursor: Option<[usize; 2]>,
    // Readline drill fields
    pub line: Option<String>,
    pub cursor_col: Option<usize>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub show_keymap: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DrillObjective {
    pub description: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub answer_display: Option<String>,
    #[serde(default)]
    pub optimal_keystrokes: Option<u32>,
}

/// Flat success condition — only one field should be set.
/// Using a flat struct with Options avoids serde untagged enum issues with TOML.
#[derive(Debug, Clone, Deserialize)]
pub struct SuccessCondition {
    #[serde(default)]
    pub keystroke: Option<KeystrokeMatch>,
    #[serde(default)]
    pub cursor_at: Option<[usize; 2]>,
    #[serde(default)]
    pub buffer_equals: Option<BufferTarget>,
    #[serde(default)]
    pub cursor_column: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BufferTarget {
    pub text: String,
    #[serde(default)]
    pub cursor: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeystrokeMatch {
    pub code: String,
    pub char: Option<String>,
    #[serde(default)]
    pub modifiers: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::DrillFile;

    #[test]
    fn test_parse_all_drill_files() {
        let drill_files = glob::glob("drills/*.toml").expect("glob pattern failed");
        for entry in drill_files {
            let path = entry.expect("glob entry failed");
            let content = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("Failed to read {}: {}", path.display(), e));
            let _file: DrillFile = toml::from_str(&content)
                .unwrap_or_else(|e| panic!("Failed to parse {}: {}", path.display(), e));
        }
    }
}
