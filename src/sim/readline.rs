use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub struct ReadlineState {
    pub buffer: Vec<char>,
    pub cursor: usize,
    pub kill_ring: Vec<String>,
    pub keystrokes: u32,
    undo_stack: Vec<(Vec<char>, usize)>,
    initial_buffer: Vec<char>,
    initial_cursor: usize,
    /// Tracks (start, len) of last yank for Alt+Y cycling
    last_yank: Option<(usize, usize)>,
    kill_ring_index: usize,
}

impl ReadlineState {
    pub fn new(line: &str, cursor: usize) -> Self {
        let buffer: Vec<char> = line.chars().collect();
        let cursor = cursor.min(buffer.len());
        Self {
            initial_buffer: buffer.clone(),
            initial_cursor: cursor,
            buffer,
            cursor,
            kill_ring: Vec::new(),
            keystrokes: 0,
            undo_stack: Vec::new(),
            last_yank: None,
            kill_ring_index: 0,
        }
    }

    pub fn buffer_as_string(&self) -> String {
        self.buffer.iter().collect()
    }

    fn save_undo(&mut self) {
        self.undo_stack.push((self.buffer.clone(), self.cursor));
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        self.keystrokes += 1;

        // Clear last_yank unless this is Alt+Y
        let is_alt_y = matches!(
            (key.code, key.modifiers),
            (KeyCode::Char('y'), m) if m == KeyModifiers::ALT
        );
        if !is_alt_y {
            self.last_yank = None;
        }

        match (key.code, key.modifiers) {
            // Ctrl shortcuts
            (KeyCode::Char('a'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.move_beginning();
                true
            }
            (KeyCode::Char('e'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.move_end();
                true
            }
            (KeyCode::Char('f'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.move_forward_char();
                true
            }
            (KeyCode::Char('b'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.move_backward_char();
                true
            }
            (KeyCode::Char('k'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.kill_to_end();
                true
            }
            (KeyCode::Char('u'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.kill_to_beginning();
                true
            }
            (KeyCode::Char('w'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.kill_word_backward();
                true
            }
            (KeyCode::Char('y'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.yank();
                true
            }
            (KeyCode::Char('d'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.delete_char_forward();
                true
            }
            (KeyCode::Char('t'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.transpose_chars();
                true
            }
            (KeyCode::Char('h'), m) if m == KeyModifiers::CONTROL => {
                self.save_undo();
                self.backspace();
                true
            }
            // Ctrl+_ : undo
            (KeyCode::Char('_'), m)
                if m == KeyModifiers::CONTROL || m == KeyModifiers::CONTROL | KeyModifiers::SHIFT =>
            {
                self.undo();
                true
            }

            // Alt shortcuts
            (KeyCode::Char('b'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.move_backward_word();
                true
            }
            (KeyCode::Char('f'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.move_forward_word();
                true
            }
            (KeyCode::Char('d'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.kill_word_forward();
                true
            }
            (KeyCode::Char('t'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.transpose_words();
                true
            }
            (KeyCode::Char('u'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.uppercase_word();
                true
            }
            (KeyCode::Char('l'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.lowercase_word();
                true
            }
            (KeyCode::Char('c'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.capitalize_word();
                true
            }
            (KeyCode::Char('\\'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.delete_horizontal_space();
                true
            }
            (KeyCode::Char('r'), m) if m == KeyModifiers::ALT => {
                self.save_undo();
                self.revert_line();
                true
            }
            (KeyCode::Char('y'), m) if m == KeyModifiers::ALT => {
                self.yank_pop();
                true
            }

            // Backspace
            (KeyCode::Backspace, _) => {
                self.save_undo();
                self.backspace();
                true
            }

            // Delete key
            (KeyCode::Delete, _) => {
                self.save_undo();
                self.delete_char_forward();
                true
            }

            // Regular character insert (no modifiers or just shift)
            (KeyCode::Char(c), m)
                if m == KeyModifiers::NONE || m == KeyModifiers::SHIFT =>
            {
                self.save_undo();
                self.insert_char(c);
                true
            }

            // Left/Right arrows
            (KeyCode::Left, _) => {
                self.save_undo();
                self.move_backward_char();
                true
            }
            (KeyCode::Right, _) => {
                self.save_undo();
                self.move_forward_char();
                true
            }
            (KeyCode::Home, _) => {
                self.save_undo();
                self.move_beginning();
                true
            }
            (KeyCode::End, _) => {
                self.save_undo();
                self.move_end();
                true
            }

            _ => false,
        }
    }

    // --- Movement ---

    fn move_beginning(&mut self) {
        self.cursor = 0;
    }

    fn move_end(&mut self) {
        self.cursor = self.buffer.len();
    }

    fn move_forward_char(&mut self) {
        if self.cursor < self.buffer.len() {
            self.cursor += 1;
        }
    }

    fn move_backward_char(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    fn move_forward_word(&mut self) {
        let len = self.buffer.len();
        let mut i = self.cursor;
        // Skip non-whitespace at current position
        while i < len && !self.buffer[i].is_whitespace() {
            i += 1;
        }
        // Skip whitespace
        while i < len && self.buffer[i].is_whitespace() {
            i += 1;
        }
        self.cursor = i;
    }

    fn move_backward_word(&mut self) {
        let mut i = self.cursor;
        // Skip whitespace backward
        while i > 0 && self.buffer[i - 1].is_whitespace() {
            i -= 1;
        }
        // Skip non-whitespace backward
        while i > 0 && !self.buffer[i - 1].is_whitespace() {
            i -= 1;
        }
        self.cursor = i;
    }

    /// Returns the position after the end of the current word (for case ops)
    fn word_end_from(&self, pos: usize) -> usize {
        let len = self.buffer.len();
        let mut i = pos;
        // Skip whitespace
        while i < len && self.buffer[i].is_whitespace() {
            i += 1;
        }
        // Skip non-whitespace
        while i < len && !self.buffer[i].is_whitespace() {
            i += 1;
        }
        i
    }

    // --- Editing ---

    fn insert_char(&mut self, c: char) {
        self.buffer.insert(self.cursor, c);
        self.cursor += 1;
    }

    fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.buffer.remove(self.cursor);
        }
    }

    fn delete_char_forward(&mut self) {
        if self.cursor < self.buffer.len() {
            self.buffer.remove(self.cursor);
        }
    }

    fn transpose_chars(&mut self) {
        if self.cursor > 0 && self.buffer.len() >= 2 {
            if self.cursor >= self.buffer.len() {
                self.buffer.swap(self.cursor - 2, self.cursor - 1);
            } else {
                self.buffer.swap(self.cursor - 1, self.cursor);
                self.cursor += 1;
            }
        }
    }

    fn transpose_words(&mut self) {
        // Bash behavior: swap the word before point with the word before that.
        // If point is inside or at end of a word, that word is "word2".
        // Cursor ends up after word2's new position.
        let len = self.buffer.len();
        if len == 0 {
            return;
        }

        let mut pos = self.cursor;

        // Back up over whitespace to find the end of word2
        if pos >= len || self.buffer[pos].is_whitespace() {
            while pos > 0 && self.buffer[pos - 1].is_whitespace() {
                pos -= 1;
            }
        }

        // Find bounds of word2 (the word the cursor is in or just after)
        let word2_end = pos;
        // Scan forward to include rest of word if cursor is mid-word
        let mut we = self.cursor;
        if we < len && !self.buffer[we].is_whitespace() {
            while we < len && !self.buffer[we].is_whitespace() {
                we += 1;
            }
        } else {
            we = word2_end;
        }
        let word2_end = we;

        let mut word2_start = pos;
        while word2_start > 0 && !self.buffer[word2_start - 1].is_whitespace() {
            word2_start -= 1;
        }

        if word2_start == 0 {
            return; // No previous word to swap with
        }

        // Find word1 (the word before word2)
        let mut word1_end = word2_start;
        while word1_end > 0 && self.buffer[word1_end - 1].is_whitespace() {
            word1_end -= 1;
        }
        let mut word1_start = word1_end;
        while word1_start > 0 && !self.buffer[word1_start - 1].is_whitespace() {
            word1_start -= 1;
        }

        if word1_start == word1_end {
            return; // word1 is empty
        }

        let word1: Vec<char> = self.buffer[word1_start..word1_end].to_vec();
        let between: Vec<char> = self.buffer[word1_end..word2_start].to_vec();
        let word2: Vec<char> = self.buffer[word2_start..word2_end].to_vec();

        let mut replacement = Vec::new();
        replacement.extend_from_slice(&word2);
        replacement.extend_from_slice(&between);
        replacement.extend_from_slice(&word1);

        let new_cursor = word1_start + replacement.len();
        self.buffer.splice(word1_start..word2_end, replacement);
        self.cursor = new_cursor.min(self.buffer.len());
    }

    fn uppercase_word(&mut self) {
        let end = self.word_end_from(self.cursor);
        for i in self.cursor..end {
            self.buffer[i] = self.buffer[i].to_uppercase().next().unwrap_or(self.buffer[i]);
        }
        self.cursor = end;
    }

    fn lowercase_word(&mut self) {
        let end = self.word_end_from(self.cursor);
        for i in self.cursor..end {
            self.buffer[i] = self.buffer[i].to_lowercase().next().unwrap_or(self.buffer[i]);
        }
        self.cursor = end;
    }

    fn capitalize_word(&mut self) {
        let end = self.word_end_from(self.cursor);
        let mut first = true;
        for i in self.cursor..end {
            if self.buffer[i].is_whitespace() {
                first = true;
            } else if first {
                self.buffer[i] = self.buffer[i].to_uppercase().next().unwrap_or(self.buffer[i]);
                first = false;
            } else {
                self.buffer[i] = self.buffer[i].to_lowercase().next().unwrap_or(self.buffer[i]);
            }
        }
        self.cursor = end;
    }

    fn delete_horizontal_space(&mut self) {
        // Delete whitespace around cursor
        let mut start = self.cursor;
        while start > 0 && self.buffer[start - 1].is_whitespace() {
            start -= 1;
        }
        let mut end = self.cursor;
        while end < self.buffer.len() && self.buffer[end].is_whitespace() {
            end += 1;
        }
        if start < end {
            self.buffer.drain(start..end);
            self.cursor = start;
        }
    }

    fn revert_line(&mut self) {
        self.buffer = self.initial_buffer.clone();
        self.cursor = self.initial_cursor;
    }

    fn undo(&mut self) {
        if let Some((buf, cur)) = self.undo_stack.pop() {
            self.buffer = buf;
            self.cursor = cur;
        }
    }

    // --- Kill ring ---

    fn kill_to_end(&mut self) {
        if self.cursor < self.buffer.len() {
            let killed: String = self.buffer.drain(self.cursor..).collect();
            self.kill_ring.push(killed);
            self.kill_ring_index = self.kill_ring.len() - 1;
        }
    }

    fn kill_to_beginning(&mut self) {
        if self.cursor > 0 {
            let killed: String = self.buffer.drain(..self.cursor).collect();
            self.kill_ring.push(killed);
            self.kill_ring_index = self.kill_ring.len() - 1;
            self.cursor = 0;
        }
    }

    fn kill_word_backward(&mut self) {
        let start = self.cursor;
        let mut i = self.cursor;
        while i > 0 && self.buffer[i - 1].is_whitespace() {
            i -= 1;
        }
        while i > 0 && !self.buffer[i - 1].is_whitespace() {
            i -= 1;
        }
        if i < start {
            let killed: String = self.buffer.drain(i..start).collect();
            self.kill_ring.push(killed);
            self.kill_ring_index = self.kill_ring.len() - 1;
            self.cursor = i;
        }
    }

    fn kill_word_forward(&mut self) {
        let start = self.cursor;
        let len = self.buffer.len();
        let mut i = self.cursor;
        while i < len && self.buffer[i].is_whitespace() {
            i += 1;
        }
        while i < len && !self.buffer[i].is_whitespace() {
            i += 1;
        }
        if i > start {
            let killed: String = self.buffer.drain(start..i).collect();
            self.kill_ring.push(killed);
            self.kill_ring_index = self.kill_ring.len() - 1;
        }
    }

    fn yank(&mut self) {
        if let Some(text) = self.kill_ring.last().cloned() {
            let chars: Vec<char> = text.chars().collect();
            let len = chars.len();
            let start = self.cursor;
            for (offset, ch) in chars.into_iter().enumerate() {
                self.buffer.insert(self.cursor + offset, ch);
            }
            self.cursor += len;
            self.last_yank = Some((start, len));
            self.kill_ring_index = self.kill_ring.len() - 1;
        }
    }

    fn yank_pop(&mut self) {
        if let Some((start, prev_len)) = self.last_yank {
            if self.kill_ring.len() < 2 {
                return;
            }
            // Cycle backward through kill ring
            if self.kill_ring_index == 0 {
                self.kill_ring_index = self.kill_ring.len() - 1;
            } else {
                self.kill_ring_index -= 1;
            }
            // Remove the previous yank
            let end = start + prev_len;
            self.buffer.drain(start..end);
            // Insert the new one
            let text: Vec<char> = self.kill_ring[self.kill_ring_index].chars().collect();
            let new_len = text.len();
            for (offset, ch) in text.into_iter().enumerate() {
                self.buffer.insert(start + offset, ch);
            }
            self.cursor = start + new_len;
            self.last_yank = Some((start, new_len));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctrl(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    fn alt(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT)
    }

    fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
    }

    #[test]
    fn test_ctrl_a_beginning() {
        let mut s = ReadlineState::new("echo hello", 10);
        s.handle_key(ctrl('a'));
        assert_eq!(s.cursor, 0);
    }

    #[test]
    fn test_ctrl_e_end() {
        let mut s = ReadlineState::new("echo hello", 0);
        s.handle_key(ctrl('e'));
        assert_eq!(s.cursor, 10);
    }

    #[test]
    fn test_ctrl_f_forward_char() {
        let mut s = ReadlineState::new("abc", 0);
        s.handle_key(ctrl('f'));
        assert_eq!(s.cursor, 1);
    }

    #[test]
    fn test_ctrl_b_backward_char() {
        let mut s = ReadlineState::new("abc", 2);
        s.handle_key(ctrl('b'));
        assert_eq!(s.cursor, 1);
    }

    #[test]
    fn test_alt_f_forward_word() {
        let mut s = ReadlineState::new("echo hello world", 0);
        s.handle_key(alt('f'));
        assert_eq!(s.cursor, 5); // past "echo" + space
    }

    #[test]
    fn test_alt_b_backward_word() {
        let mut s = ReadlineState::new("echo hello world", 16);
        s.handle_key(alt('b'));
        assert_eq!(s.cursor, 11); // start of "world"
    }

    #[test]
    fn test_alt_b_from_middle() {
        let mut s = ReadlineState::new("docker compose up -d", 20);
        s.handle_key(alt('b'));
        assert_eq!(s.cursor, 18); // start of "-d" (index 18)
    }

    #[test]
    fn test_ctrl_k_kill_to_end() {
        let mut s = ReadlineState::new("echo wrong stuff", 5);
        s.handle_key(ctrl('k'));
        assert_eq!(s.buffer_as_string(), "echo ");
        assert_eq!(s.cursor, 5);
        assert_eq!(s.kill_ring.last().unwrap(), "wrong stuff");
    }

    #[test]
    fn test_ctrl_u_kill_to_beginning() {
        let mut s = ReadlineState::new("WRONG=1 ./run.sh", 8);
        s.handle_key(ctrl('u'));
        assert_eq!(s.buffer_as_string(), "./run.sh");
        assert_eq!(s.cursor, 0);
    }

    #[test]
    fn test_ctrl_w_kill_word_backward() {
        let mut s = ReadlineState::new("git push origin mian", 20);
        s.handle_key(ctrl('w'));
        assert_eq!(s.buffer_as_string(), "git push origin ");
        assert_eq!(s.cursor, 16);
    }

    #[test]
    fn test_alt_d_kill_word_forward() {
        let mut s = ReadlineState::new("hello world", 0);
        s.handle_key(alt('d'));
        assert_eq!(s.buffer_as_string(), " world");
        assert_eq!(s.cursor, 0);
    }

    #[test]
    fn test_ctrl_y_yank() {
        let mut s = ReadlineState::new("hello world", 0);
        s.handle_key(ctrl('k')); // kill "hello world"
        assert_eq!(s.buffer_as_string(), "");
        s.handle_key(ctrl('y')); // yank it back
        assert_eq!(s.buffer_as_string(), "hello world");
    }

    #[test]
    fn test_kill_and_yank_rearrange() {
        let mut s = ReadlineState::new("world hello", 5);
        s.handle_key(ctrl('w')); // kills "world", buffer = " hello", cursor=0
        s.handle_key(ctrl('e')); // cursor = 6 (end of " hello")
        s.handle_key(ctrl('y')); // yanks "world", buffer = " helloworld"
        assert!(s.buffer_as_string().contains("world"));
    }

    #[test]
    fn test_insert_char() {
        let mut s = ReadlineState::new("hllo", 1);
        s.handle_key(key('e'));
        assert_eq!(s.buffer_as_string(), "hello");
        assert_eq!(s.cursor, 2);
    }

    #[test]
    fn test_backspace() {
        let mut s = ReadlineState::new("helllo", 4);
        s.handle_key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
        assert_eq!(s.buffer_as_string(), "hello");
        assert_eq!(s.cursor, 3);
    }

    #[test]
    fn test_delete_forward() {
        let mut s = ReadlineState::new("helllo", 3);
        s.handle_key(ctrl('d'));
        assert_eq!(s.buffer_as_string(), "hello");
        assert_eq!(s.cursor, 3);
    }

    #[test]
    fn test_transpose() {
        let mut s = ReadlineState::new("teh", 2);
        s.handle_key(ctrl('t'));
        assert_eq!(s.buffer_as_string(), "the");
    }

    #[test]
    fn test_keystroke_counting() {
        let mut s = ReadlineState::new("test", 0);
        s.handle_key(ctrl('e'));
        s.handle_key(ctrl('a'));
        assert_eq!(s.keystrokes, 2);
    }

    // --- New tests ---

    #[test]
    fn test_undo() {
        let mut s = ReadlineState::new("hello", 5);
        s.handle_key(ctrl('k')); // does nothing (cursor at end)
        s.handle_key(ctrl('u')); // kills "hello"
        assert_eq!(s.buffer_as_string(), "");
        s.handle_key(KeyEvent::new(
            KeyCode::Char('_'),
            KeyModifiers::CONTROL,
        ));
        assert_eq!(s.buffer_as_string(), "hello");
    }

    #[test]
    fn test_alt_u_uppercase_word() {
        let mut s = ReadlineState::new("hello world", 0);
        s.handle_key(alt('u'));
        assert_eq!(s.buffer_as_string(), "HELLO world");
        assert_eq!(s.cursor, 5);
    }

    #[test]
    fn test_alt_l_lowercase_word() {
        let mut s = ReadlineState::new("HELLO WORLD", 0);
        s.handle_key(alt('l'));
        assert_eq!(s.buffer_as_string(), "hello WORLD");
        assert_eq!(s.cursor, 5);
    }

    #[test]
    fn test_alt_c_capitalize_word() {
        let mut s = ReadlineState::new("hello world", 0);
        s.handle_key(alt('c'));
        assert_eq!(s.buffer_as_string(), "Hello world");
        assert_eq!(s.cursor, 5);
    }

    #[test]
    fn test_alt_t_transpose_words() {
        let mut s = ReadlineState::new("foo bar", 7);
        s.handle_key(alt('t'));
        assert_eq!(s.buffer_as_string(), "bar foo");
    }

    #[test]
    fn test_alt_t_transpose_words_between() {
        let mut s = ReadlineState::new("one two three", 7);
        // cursor at end of "two" — swaps "one" and "two"
        s.handle_key(alt('t'));
        assert_eq!(s.buffer_as_string(), "two one three");
        assert_eq!(s.cursor, 7);
    }

    #[test]
    fn test_delete_horizontal_space() {
        let mut s = ReadlineState::new("hello   world", 7);
        s.handle_key(alt('\\'));
        assert_eq!(s.buffer_as_string(), "helloworld");
    }

    #[test]
    fn test_revert_line() {
        let mut s = ReadlineState::new("original text", 0);
        s.handle_key(ctrl('k')); // kill all
        assert_eq!(s.buffer_as_string(), "");
        s.handle_key(alt('r')); // revert
        assert_eq!(s.buffer_as_string(), "original text");
        assert_eq!(s.cursor, 0);
    }

    #[test]
    fn test_yank_pop() {
        let mut s = ReadlineState::new("aaa bbb ccc", 0);
        // Kill three words to build up kill ring
        s.handle_key(alt('d')); // kill "aaa", ring = ["aaa"]
        s.handle_key(alt('d')); // kill " bbb", ring = ["aaa", " bbb"]
        s.handle_key(alt('d')); // kill " ccc", ring = ["aaa", " bbb", " ccc"]
        assert_eq!(s.buffer_as_string(), "");
        // Yank last killed (" ccc")
        s.handle_key(ctrl('y'));
        assert_eq!(s.buffer_as_string(), " ccc");
        // Yank-pop to get " bbb" instead
        s.handle_key(alt('y'));
        assert_eq!(s.buffer_as_string(), " bbb");
        // Yank-pop again to get "aaa"
        s.handle_key(alt('y'));
        assert_eq!(s.buffer_as_string(), "aaa");
    }
}
