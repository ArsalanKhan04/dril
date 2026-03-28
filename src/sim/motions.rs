use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::state::{CharSearch, CharSearchResult, SimState};

impl SimState {
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        self.keystrokes += 1;

        // If we're waiting for a character (after f/F/t/T)
        if let Some(search_kind) = self.char_pending.take() {
            if let KeyCode::Char(ch) = key.code {
                self.last_char_search = Some(CharSearchResult {
                    kind: search_kind.clone(),
                    ch,
                });
                self.execute_char_search(&search_kind, ch);
                return true;
            }
            return false;
        }

        // If 'g' was pressed, waiting for second key
        if self.g_pending {
            self.g_pending = false;
            match key.code {
                KeyCode::Char('g') => {
                    self.row = 0;
                    self.col = 0;
                    return true;
                }
                _ => return false,
            }
        }

        match key.code {
            // Basic motions
            KeyCode::Char('h') => self.move_left(),
            KeyCode::Char('j') => self.move_down(),
            KeyCode::Char('k') => self.move_up(),
            KeyCode::Char('l') => self.move_right(),

            // Word motions
            KeyCode::Char('w') => self.move_word_forward(),
            KeyCode::Char('W') => self.move_word_forward_big(),
            KeyCode::Char('b') => self.move_word_backward(),
            KeyCode::Char('B') => self.move_word_backward_big(),
            KeyCode::Char('e') => self.move_word_end(),
            KeyCode::Char('E') => self.move_word_end_big(),

            // Line motions
            KeyCode::Char('0') => {
                self.col = 0;
                true
            }
            KeyCode::Char('^') => {
                self.move_first_nonblank();
                true
            }
            KeyCode::Char('$') => {
                self.move_end_of_line();
                true
            }

            // File motions
            KeyCode::Char('g') => {
                self.g_pending = true;
                true
            }
            KeyCode::Char('G') => {
                self.row = self.lines.len().saturating_sub(1);
                self.col = 0;
                true
            }

            // Character search
            KeyCode::Char('f') => {
                self.char_pending = Some(CharSearch::FindForward);
                true
            }
            KeyCode::Char('F') => {
                self.char_pending = Some(CharSearch::FindBackward);
                true
            }
            KeyCode::Char('t') => {
                self.char_pending = Some(CharSearch::TillForward);
                true
            }
            KeyCode::Char('T') => {
                self.char_pending = Some(CharSearch::TillBackward);
                true
            }
            KeyCode::Char(';') => {
                self.repeat_char_search(false);
                true
            }
            KeyCode::Char(',') => {
                self.repeat_char_search(true);
                true
            }

            // Paragraph motions
            KeyCode::Char('}') => {
                self.move_paragraph_forward();
                true
            }
            KeyCode::Char('{') => {
                self.move_paragraph_backward();
                true
            }

            // Matching bracket
            KeyCode::Char('%') => {
                self.move_matching_bracket();
                true
            }

            // Scroll (simplified)
            KeyCode::Char('d') if key.modifiers == KeyModifiers::CONTROL => {
                let half = 12;
                self.row = (self.row + half).min(self.lines.len().saturating_sub(1));
                self.clamp_col();
                true
            }
            KeyCode::Char('u') if key.modifiers == KeyModifiers::CONTROL => {
                self.row = self.row.saturating_sub(12);
                self.clamp_col();
                true
            }

            _ => false,
        }
    }

    fn move_left(&mut self) -> bool {
        if self.col > 0 {
            self.col -= 1;
        }
        true
    }

    fn move_right(&mut self) -> bool {
        if self.col < self.line_len().saturating_sub(1) {
            self.col += 1;
        }
        true
    }

    fn move_up(&mut self) -> bool {
        if self.row > 0 {
            self.row -= 1;
            self.clamp_col();
        }
        true
    }

    fn move_down(&mut self) -> bool {
        if self.row < self.lines.len().saturating_sub(1) {
            self.row += 1;
            self.clamp_col();
        }
        true
    }

    fn move_first_nonblank(&mut self) {
        let chars = self.current_chars();
        self.col = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(0);
    }

    fn move_end_of_line(&mut self) {
        self.col = self.line_len().saturating_sub(1);
    }

    fn move_word_forward(&mut self) -> bool {
        let chars = self.current_chars();
        let len = chars.len();
        if self.col >= len.saturating_sub(1) {
            if self.row < self.lines.len() - 1 {
                self.row += 1;
                self.col = 0;
                let new_chars = self.current_chars();
                while self.col < new_chars.len() && new_chars[self.col].is_whitespace() {
                    self.col += 1;
                }
            }
            return true;
        }

        let mut i = self.col;
        if i < len && is_word_char(chars[i]) {
            while i < len && is_word_char(chars[i]) {
                i += 1;
            }
        } else if i < len && is_punct(chars[i]) {
            while i < len && is_punct(chars[i]) {
                i += 1;
            }
        } else {
            i += 1;
        }
        while i < len && chars[i].is_whitespace() {
            i += 1;
        }

        if i < len {
            self.col = i;
        } else if self.row < self.lines.len() - 1 {
            self.row += 1;
            self.col = 0;
        } else {
            self.col = len.saturating_sub(1);
        }
        true
    }

    fn move_word_forward_big(&mut self) -> bool {
        let chars = self.current_chars();
        let len = chars.len();
        let mut i = self.col;
        while i < len && !chars[i].is_whitespace() {
            i += 1;
        }
        while i < len && chars[i].is_whitespace() {
            i += 1;
        }

        if i < len {
            self.col = i;
        } else if self.row < self.lines.len() - 1 {
            self.row += 1;
            self.col = 0;
        }
        true
    }

    fn move_word_backward(&mut self) -> bool {
        if self.col == 0 {
            if self.row > 0 {
                self.row -= 1;
                self.col = self.line_len().saturating_sub(1);
            }
            return true;
        }

        let chars = self.current_chars();
        let mut i = self.col.saturating_sub(1);
        while i > 0 && chars[i].is_whitespace() {
            i -= 1;
        }
        if is_word_char(chars[i]) {
            while i > 0 && is_word_char(chars[i - 1]) {
                i -= 1;
            }
        } else if is_punct(chars[i]) {
            while i > 0 && is_punct(chars[i - 1]) {
                i -= 1;
            }
        }
        self.col = i;
        true
    }

    fn move_word_backward_big(&mut self) -> bool {
        if self.col == 0 {
            if self.row > 0 {
                self.row -= 1;
                self.col = self.line_len().saturating_sub(1);
            }
            return true;
        }
        let chars = self.current_chars();
        let mut i = self.col.saturating_sub(1);
        while i > 0 && chars[i].is_whitespace() {
            i -= 1;
        }
        while i > 0 && !chars[i - 1].is_whitespace() {
            i -= 1;
        }
        self.col = i;
        true
    }

    fn move_word_end(&mut self) -> bool {
        let chars = self.current_chars();
        let len = chars.len();
        let mut i = self.col + 1;
        if i >= len {
            if self.row < self.lines.len() - 1 {
                self.row += 1;
                self.col = 0;
                return self.move_word_end();
            }
            return true;
        }
        while i < len && chars[i].is_whitespace() {
            i += 1;
        }
        if i < len && is_word_char(chars[i]) {
            while i + 1 < len && is_word_char(chars[i + 1]) {
                i += 1;
            }
        } else if i < len && is_punct(chars[i]) {
            while i + 1 < len && is_punct(chars[i + 1]) {
                i += 1;
            }
        }
        self.col = i.min(len.saturating_sub(1));
        true
    }

    fn move_word_end_big(&mut self) -> bool {
        let chars = self.current_chars();
        let len = chars.len();
        let mut i = self.col + 1;
        while i < len && chars[i].is_whitespace() {
            i += 1;
        }
        while i + 1 < len && !chars[i + 1].is_whitespace() {
            i += 1;
        }
        self.col = i.min(len.saturating_sub(1));
        true
    }

    fn execute_char_search(&mut self, kind: &CharSearch, ch: char) {
        let chars = self.current_chars();
        match kind {
            CharSearch::FindForward => {
                if self.col + 1 < chars.len() {
                    if let Some(pos) = chars[self.col + 1..].iter().position(|&c| c == ch) {
                        self.col = self.col + 1 + pos;
                    }
                }
            }
            CharSearch::FindBackward => {
                if let Some(pos) = chars[..self.col].iter().rposition(|&c| c == ch) {
                    self.col = pos;
                }
            }
            CharSearch::TillForward => {
                if self.col + 1 < chars.len() {
                    if let Some(pos) = chars[self.col + 1..].iter().position(|&c| c == ch) {
                        self.col += pos; // one before the match
                    }
                }
            }
            CharSearch::TillBackward => {
                if let Some(pos) = chars[..self.col].iter().rposition(|&c| c == ch) {
                    self.col = pos + 1; // one after the match
                }
            }
        }
    }

    fn repeat_char_search(&mut self, reverse: bool) {
        if let Some(last) = self.last_char_search.clone() {
            let kind = if reverse {
                match last.kind {
                    CharSearch::FindForward => CharSearch::FindBackward,
                    CharSearch::FindBackward => CharSearch::FindForward,
                    CharSearch::TillForward => CharSearch::TillBackward,
                    CharSearch::TillBackward => CharSearch::TillForward,
                }
            } else {
                last.kind
            };
            self.execute_char_search(&kind, last.ch);
        }
    }

    fn move_paragraph_forward(&mut self) {
        let mut r = self.row + 1;
        while r < self.lines.len() && !self.lines[r].trim().is_empty() {
            r += 1;
        }
        self.row = r.min(self.lines.len().saturating_sub(1));
        self.col = 0;
    }

    fn move_paragraph_backward(&mut self) {
        let mut r = self.row.saturating_sub(1);
        while r > 0 && !self.lines[r].trim().is_empty() {
            r -= 1;
        }
        self.row = r;
        self.col = 0;
    }

    fn move_matching_bracket(&mut self) {
        let chars = self.current_chars();
        let current = chars.get(self.col).copied();
        let (target, forward) = match current {
            Some('(') => (')', true),
            Some(')') => ('(', false),
            Some('[') => (']', true),
            Some(']') => ('[', false),
            Some('{') => ('}', true),
            Some('}') => ('{', false),
            _ => return,
        };

        let open = chars[self.col];
        let mut depth = 0i32;
        if forward {
            for (i, &ch) in chars.iter().enumerate().skip(self.col) {
                if ch == open {
                    depth += 1;
                }
                if ch == target {
                    depth -= 1;
                }
                if depth == 0 {
                    self.col = i;
                    return;
                }
            }
        } else {
            for i in (0..=self.col).rev() {
                if chars[i] == open {
                    depth += 1;
                }
                if chars[i] == target {
                    depth -= 1;
                }
                if depth == 0 {
                    self.col = i;
                    return;
                }
            }
        }
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_punct(c: char) -> bool {
    !c.is_alphanumeric() && c != '_' && !c.is_whitespace()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::empty())
    }

    #[test]
    fn test_h_motion() {
        let mut state = SimState::new("hello", [0, 3]);
        state.handle_key(key('h'));
        assert_eq!(state.col, 2);
    }

    #[test]
    fn test_l_motion() {
        let mut state = SimState::new("hello", [0, 0]);
        state.handle_key(key('l'));
        assert_eq!(state.col, 1);
    }

    #[test]
    fn test_j_motion() {
        let mut state = SimState::new("line1\nline2\nline3", [0, 0]);
        state.handle_key(key('j'));
        assert_eq!(state.row, 1);
    }

    #[test]
    fn test_k_motion() {
        let mut state = SimState::new("line1\nline2\nline3", [2, 0]);
        state.handle_key(key('k'));
        assert_eq!(state.row, 1);
    }

    #[test]
    fn test_w_motion() {
        let mut state = SimState::new("hello world foo", [0, 0]);
        state.handle_key(key('w'));
        assert_eq!(state.col, 6);
    }

    #[test]
    fn test_b_motion() {
        let mut state = SimState::new("hello world foo", [0, 12]);
        state.handle_key(key('b'));
        assert_eq!(state.col, 6);
    }

    #[test]
    fn test_e_motion() {
        let mut state = SimState::new("hello world", [0, 0]);
        state.handle_key(key('e'));
        assert_eq!(state.col, 4);
    }

    #[test]
    fn test_0_motion() {
        let mut state = SimState::new("hello world", [0, 5]);
        state.handle_key(key('0'));
        assert_eq!(state.col, 0);
    }

    #[test]
    fn test_caret_motion() {
        let mut state = SimState::new("    hello", [0, 8]);
        state.handle_key(key('^'));
        assert_eq!(state.col, 4);
    }

    #[test]
    fn test_dollar_motion() {
        let mut state = SimState::new("hello world", [0, 0]);
        state.handle_key(key('$'));
        assert_eq!(state.col, 10);
    }

    #[test]
    fn test_f_motion() {
        let mut state = SimState::new("hello world", [0, 0]);
        state.handle_key(key('f'));
        state.handle_key(key('o'));
        assert_eq!(state.col, 4);
    }

    #[test]
    fn test_t_motion() {
        let mut state = SimState::new("hello world", [0, 0]);
        state.handle_key(key('t'));
        state.handle_key(key('o'));
        assert_eq!(state.col, 3);
    }

    #[test]
    fn test_gg_motion() {
        let mut state = SimState::new("line1\nline2\nline3", [2, 3]);
        state.handle_key(key('g'));
        state.handle_key(key('g'));
        assert_eq!(state.row, 0);
        assert_eq!(state.col, 0);
    }

    #[test]
    fn test_big_g_motion() {
        let mut state = SimState::new("line1\nline2\nline3", [0, 0]);
        state.handle_key(key('G'));
        assert_eq!(state.row, 2);
    }

    #[test]
    fn test_percent_motion() {
        let mut state = SimState::new("(hello)", [0, 0]);
        state.handle_key(key('%'));
        assert_eq!(state.col, 6);
    }

    #[test]
    fn test_paragraph_forward() {
        let mut state = SimState::new("line1\nline2\n\nline4", [0, 0]);
        state.handle_key(key('}'));
        assert_eq!(state.row, 2);
    }

    #[test]
    fn test_semicolon_repeat() {
        let mut state = SimState::new("a, b, c, d", [0, 0]);
        state.handle_key(key('f'));
        state.handle_key(key(','));
        assert_eq!(state.col, 1);
        state.handle_key(key(';'));
        assert_eq!(state.col, 4);
    }
}
