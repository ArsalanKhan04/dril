use anyhow::{Context, Result};

use crate::drill::types::{Drill, DrillFile};

pub fn load_drills(path: &str) -> Result<Vec<Drill>> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read drill file: {}", path))?;
    let file: DrillFile = toml::from_str(&content)
        .with_context(|| format!("Failed to parse drill file: {}", path))?;
    Ok(file.drill)
}

pub fn load_content(path: &str) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("Failed to read content file: {}", path))
}
