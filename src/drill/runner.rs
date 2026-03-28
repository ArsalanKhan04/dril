use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::{Duration, Instant};

use crate::drill::types::{Drill, KeystrokeMatch};
use crate::sim::readline::ReadlineState;
use crate::sim::state::SimState;

pub enum DrillResult {
    Quit,
    Reset,
    Success { keystrokes: u32, elapsed: Duration },
}

pub struct DrillRunner {
    pub drill: Drill,
    pub sim_state: Option<SimState>,
    pub readline_state: Option<ReadlineState>,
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

        let readline_state = if drill.drill_type == "readline" {
            let line = drill.setup.line.as_deref().unwrap_or("");
            let cursor_col = drill.setup.cursor_col.unwrap_or(line.len());
            Some(ReadlineState::new(line, cursor_col))
        } else {
            None
        };

        DrillRunner {
            drill,
            sim_state,
            readline_state,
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

        // Ctrl+G: reset drill
        if key.code == KeyCode::Char('g') && key.modifiers == KeyModifiers::CONTROL {
            return Some(DrillResult::Reset);
        }

        // Hint key (but not for readline drills where ? might be typed)
        if self.drill.drill_type != "readline"
            && (key.code == KeyCode::Char('?')
                || (key.code == KeyCode::Char('/') && key.modifiers == KeyModifiers::SHIFT))
        {
            let max_hints = self.drill.hints.len() as u8;
            if self.hint_level < max_hints {
                self.hint_level += 1;
            }
            return None;
        }

        // For readline drills, use Esc as hint key instead
        if self.drill.drill_type == "readline" && key.code == KeyCode::Esc {
            let max_hints = self.drill.hints.len() as u8;
            if self.hint_level < max_hints {
                self.hint_level += 1;
            }
            return None;
        }

        match self.drill.drill_type.as_str() {
            "keystroke" => self.handle_keystroke_input(key),
            "motion" => self.handle_motion_input(key),
            "readline" => self.handle_readline_input(key),
            _ => None,
        }
    }

    fn handle_keystroke_input(&mut self, key: KeyEvent) -> Option<DrillResult> {
        self.keystroke_count += 1;

        if let Some(ref keystroke) = self.drill.success.keystroke {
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

            if let Some(cursor_at) = &self.drill.success.cursor_at {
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

    fn handle_readline_input(&mut self, key: KeyEvent) -> Option<DrillResult> {
        if let Some(ref mut state) = self.readline_state {
            state.handle_key(key);

            if let Some(cursor_column) = self.drill.success.cursor_column {
                if state.cursor == cursor_column {
                    return Some(DrillResult::Success {
                        keystrokes: state.keystrokes,
                        elapsed: self.start_time.elapsed(),
                    });
                }
            }

            if let Some(ref buffer_equals) = self.drill.success.buffer_equals {
                let text_matches = state.buffer_as_string() == buffer_equals.text;
                let cursor_matches = buffer_equals
                    .cursor
                    .is_none_or(|c| state.cursor == c);
                if text_matches && cursor_matches {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drill::loader::load_drills;

    fn ctrl(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    #[test]
    fn test_kill_to_end_drill() {
        let drills = load_drills("drills/module01_shell.toml").unwrap();
        let drill = drills
            .iter()
            .find(|d| d.id == "shell-rl-kill-end")
            .unwrap()
            .clone();

        assert_eq!(drill.setup.line.as_deref(), Some("echo wrong stuff"));
        assert_eq!(drill.setup.cursor_col, Some(4));

        let mut runner = DrillRunner::new(drill);
        let result = runner.handle_input(ctrl('k'));
        assert!(
            matches!(result, Some(DrillResult::Success { .. })),
            "Ctrl+K should complete the kill-to-end drill, buffer is: {:?}",
            runner.readline_state.as_ref().map(|s| s.buffer_as_string())
        );
    }
}
