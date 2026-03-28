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
    pub buffer: Option<String>,
    pub cursor: Option<[usize; 2]>,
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

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum SuccessCondition {
    Keystroke { keystroke: KeystrokeMatch },
    CursorAt { cursor_at: [usize; 2] },
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeystrokeMatch {
    pub code: String,
    pub char: Option<String>,
    #[serde(default)]
    pub modifiers: Vec<String>,
}
