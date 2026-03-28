use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::{Duration, Instant};

use crate::drill::types::{Drill, KeystrokeMatch, SuccessCondition};
use crate::sim::state::SimState;

pub enum DrillResult {
    Quit,
    Success { keystrokes: u32, elapsed: Duration },
}

pub struct DrillRunner {
    pub drill: Drill,
    pub sim_state: Option<SimState>,
    pub last_wrong: bool,
    pub hint_level: u8,
    pub start_time: Instant,
    pub keystroke_count: u32,
}

impl DrillRunner {
    pub fn new(drill: Drill) -> Self {
        let sim_state = if drill.drill_type == "motion" {
            let buffer = drill.setup.buffer.as_deref().unwrap_or("");
            let cursor = drill.setup.cursor.unwrap_or([0, 0]);
            Some(SimState::new(buffer, cursor))
        } else {
            None
        };

        DrillRunner {
            drill,
            sim_state,
            last_wrong: false,
            hint_level: 0,
            start_time: Instant::now(),
            keystroke_count: 0,
        }
    }

    pub fn handle_input(&mut self, key: KeyEvent) -> Option<DrillResult> {
        // Ctrl+Q: quit drill
        if key.code == KeyCode::Char('q') && key.modifiers == KeyModifiers::CONTROL {
            return Some(DrillResult::Quit);
        }

        // Hint key
        if key.code == KeyCode::Char('?')
            || (key.code == KeyCode::Char('/') && key.modifiers == KeyModifiers::SHIFT)
        {
            let max_hints = self.drill.hints.len() as u8;
            if self.hint_level < max_hints {
                self.hint_level += 1;
            }
            return None;
        }

        match self.drill.drill_type.as_str() {
            "keystroke" => self.handle_keystroke_input(key),
            "motion" => self.handle_motion_input(key),
            _ => None,
        }
    }

    fn handle_keystroke_input(&mut self, key: KeyEvent) -> Option<DrillResult> {
        self.keystroke_count += 1;

        if let SuccessCondition::Keystroke { ref keystroke } = self.drill.success {
            if check_keystroke(&key, keystroke) {
                return Some(DrillResult::Success {
                    keystrokes: self.keystroke_count,
                    elapsed: self.start_time.elapsed(),
                });
            }
        }
        self.last_wrong = true;
        None
    }

    fn handle_motion_input(&mut self, key: KeyEvent) -> Option<DrillResult> {
        if let Some(ref mut state) = self.sim_state {
            state.handle_key(key);

            // Check success condition
            if let SuccessCondition::CursorAt { cursor_at } = &self.drill.success {
                if state.row == cursor_at[0] && state.col == cursor_at[1] {
                    return Some(DrillResult::Success {
                        keystrokes: state.keystrokes,
                        elapsed: self.start_time.elapsed(),
                    });
                }
            }
        }
        None
    }
}

pub fn check_keystroke(key: &KeyEvent, expected: &KeystrokeMatch) -> bool {
    let expected_mods = parse_modifiers(&expected.modifiers);
    if key.modifiers != expected_mods {
        return false;
    }

    match expected.code.as_str() {
        "Char" => {
            if let KeyCode::Char(c) = key.code {
                expected.char.as_ref().is_some_and(|ec| ec.starts_with(c))
            } else {
                false
            }
        }
        "Esc" => key.code == KeyCode::Esc,
        "Enter" => key.code == KeyCode::Enter,
        "Tab" => key.code == KeyCode::Tab,
        _ => false,
    }
}

fn parse_modifiers(mods: &[String]) -> KeyModifiers {
    let mut result = KeyModifiers::empty();
    for m in mods {
        match m.as_str() {
            "Control" => result |= KeyModifiers::CONTROL,
            "Alt" => result |= KeyModifiers::ALT,
            "Shift" => result |= KeyModifiers::SHIFT,
            _ => {}
        }
    }
    result
}
