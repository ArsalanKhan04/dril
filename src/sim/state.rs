#[derive(Clone)]
pub enum CharSearch {
    FindForward,
    FindBackward,
    TillForward,
    TillBackward,
}

#[derive(Clone)]
pub struct CharSearchResult {
    pub kind: CharSearch,
    pub ch: char,
}

pub struct SimState {
    pub lines: Vec<String>,
    pub row: usize,
    pub col: usize,
    pub char_pending: Option<CharSearch>,
    pub last_char_search: Option<CharSearchResult>,
    pub g_pending: bool,
    pub keystrokes: u32,
}

impl SimState {
    pub fn new(buffer: &str, cursor: [usize; 2]) -> Self {
        let lines: Vec<String> = buffer.lines().map(|l| l.to_string()).collect();
        // Ensure at least one line
        let lines = if lines.is_empty() {
            vec![String::new()]
        } else {
            lines
        };
        Self {
            lines,
            row: cursor[0],
            col: cursor[1],
            char_pending: None,
            last_char_search: None,
            g_pending: false,
            keystrokes: 0,
        }
    }

    pub fn line_len(&self) -> usize {
        self.lines.get(self.row).map_or(0, |l| l.len())
    }

    pub fn clamp_col(&mut self) {
        let max = self.line_len().saturating_sub(1);
        self.col = self.col.min(max);
    }

    pub fn current_chars(&self) -> Vec<char> {
        self.lines[self.row].chars().collect()
    }
}
