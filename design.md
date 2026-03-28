# dril — Interactive Teaching Design

## Problem Statement

Teaching terminal tools (vim, tmux, bash, lazygit) through drills requires the user to *actually execute* keybindings. The input experience must feel native — not a toy simulation where Ctrl+W does something fake. The app needs to:

1. **Capture input** — intercept keystrokes before the terminal processes them
2. **Verify correctness** — check if the user performed the right action
3. **Provide feedback** — show success/failure, score, hints

The challenge: different tools have fundamentally different input models. Vim is modal. Tmux uses a prefix key. Bash uses readline. Lazygit has its own TUI. A single approach can't serve all drill types well. Some drills only need "did you press the right key?" while others need "did vim actually transform this file correctly?"

This leads to the **hybrid architecture**: two teaching modes in one app, chosen per-drill.


## Hybrid Architecture

### Why Hybrid

~70% of the curriculum drills are keystroke or motion recognition — "press Ctrl+A", "move to the next word with `w`", "what key stages all files in lazygit?" These don't need a real program running. A lightweight simulation that captures keystrokes and tracks cursor position is fast, simple, and sufficient.

~30% of drills need real program behavior — "delete all blank lines in vim using `:g`", "interactive rebase these commits in lazygit", "create a 3-pane tmux layout". These require spawning the actual program in a pseudo-terminal (PTY) and verifying the outcome.

Building simulation mode first delivers a working app fast. PTY mode is added incrementally for advanced drills.

### Two Modes

| | Simulation Mode | PTY Mode |
|---|---|---|
| **How** | Raw terminal capture, internal state | Embedded real program via PTY |
| **Feels like** | Typing test / quiz | Using the real tool |
| **Complexity** | Low | High |
| **Verification** | Keystroke match, cursor position | Screen state, file diff |
| **Covers** | ~70% of drills | ~30% of drills |

### Architecture

```
┌─────────────────────────────────────────────────┐
│               dril TUI                   │
│                                                 │
│  ┌───────────────────────────────────────────┐  │
│  │  Drill Router                             │  │
│  │  (loads drill definition, picks mode)     │  │
│  └──────┬─────────────────┬──────────────────┘  │
│         │                 │                     │
│    ┌────▼─────┐     ┌─────▼───────────────┐    │
│    │ Sim Mode │     │ PTY Mode            │    │
│    │          │     │                     │    │
│    │crossterm │     │ nix::pty::forkpty   │    │
│    │raw input │     │       ↕             │    │
│    │          │     │ alacritty_terminal  │    │
│    │internal  │     │   (parse output)    │    │
│    │state     │     │                     │    │
│    └────┬─────┘     └─────┬───────────────┘    │
│         │                 │                     │
│    ┌────▼─────────────────▼───────────────┐    │
│    │  Verification Engine                 │    │
│    │  - keystroke match                   │    │
│    │  - cursor position check             │    │
│    │  - screen state diff                 │    │
│    │  - file content diff                 │    │
│    │  - git/filesystem state check        │    │
│    └────┬─────────────────────────────────┘    │
│         │                                      │
│    ┌────▼─────────────────────────────────┐    │
│    │  Scoring + Feedback                  │    │
│    │  - keystroke count vs optimal        │    │
│    │  - time tracking                     │    │
│    │  - hints (progressive reveal)        │    │
│    │  - progress persistence              │    │
│    │  - spaced repetition scheduling      │    │
│    └──────────────────────────────────────┘    │
│                                                 │
│  ┌───────────────────────────────────────────┐  │
│  │  ratatui render loop                     │  │
│  │  - drill objective (top bar)             │  │
│  │  - sim area OR embedded terminal (center)│  │
│  │  - progress / hints / score (bottom bar) │  │
│  └───────────────────────────────────────────┘  │
└─────────────────────────────────────────────────┘
```


## Mode 1: Simulation Mode

### How It Works

The app uses `crossterm` to put the terminal in raw mode. Every keystroke goes directly to the app — no line buffering, no signal processing. The app maintains internal state (text buffer, cursor position, vim mode) and updates it on each keystroke. After each update, it checks if the drill's success condition is met.

No child process is spawned. Everything runs in-process.

### What It Covers

**Keystroke recognition drills** — "Press Ctrl+W"
- App captures key event, checks if it matches the expected key
- Shows green (correct) or red (wrong) feedback
- Covers: Module 1.1 (readline), 4.1–4.3 (tmux prefix keys), 14.1 (tmux advanced keys)

**Vim motion drills** — "Move cursor to the start of 'brown'"
- App shows text with a highlighted target position
- User navigates using vim motions (w, b, f, etc.)
- Internal cursor tracking verifies position after each keystroke
- Multiple solutions accepted (e.g., `2w` or `ww` or `fB` are all valid)
- Covers: Module 2.1–2.2 (motions), 2.4 (text objects — highlight what `iw` would select)

**Vim operator drills** — "Delete this word"
- User types `daw` → internal buffer applies the delete → verify buffer state
- Internal buffer implements d/c/y for common motions and text objects
- Not a full vim implementation — just enough for drills
- Covers: Module 2.3 (operators), 3.1 (visual mode), 3.2 (search — simplified)

**Recall/quiz drills** — "What command stages all files in lazygit?"
- User types the key(s), app checks exact match
- Covers: Modules 5–6 (CLI flags), 8.1 (lazygit keys), 10–11 (plugin keys), 15 (scripting)

### Internal State Model

```rust
struct SimState {
    /// Lines of text in the practice buffer
    buffer: Vec<String>,
    /// Current cursor position (row, col)
    cursor: (usize, usize),
    /// Current vim mode
    mode: VimMode,
    /// Pending operator waiting for a motion (e.g., after pressing 'd')
    pending_op: Option<Op>,
    /// Count prefix (e.g., the '3' in '3w')
    pending_count: Option<usize>,
    /// Simplified register storage
    registers: HashMap<char, String>,
    /// Visual mode anchor position
    visual_anchor: Option<(usize, usize)>,
    /// Total keystrokes in this drill
    keystrokes: u32,
    /// When the drill started
    started: Instant,
}

enum VimMode { Normal, Insert, Visual, VisualLine, VisualBlock }
enum Op { Delete, Change, Yank, Indent, Unindent }
```

### What Simulation Mode Does NOT Handle

- Full vim command-line parsing (no `:set`, no complex `:s///` regex)
- Undo tree, marks, macros — these go to PTY mode
- Any multi-process behavior
- Scrolling beyond the visible buffer (drills use short texts)

### Code Sketch — Simulation Drill Loop

```rust
use crossterm::event::{self, Event, KeyCode, KeyModifiers, KeyEvent};
use std::time::Duration;

fn run_simulation_drill(drill: &SimDrill) -> Result<DrillResult> {
    let mut state = SimState::new(&drill.initial_buffer, drill.start_cursor);

    loop {
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                // Global escape hatch
                if key.code == KeyCode::Char('q')
                    && key.modifiers == KeyModifiers::CONTROL
                {
                    return Ok(DrillResult::Quit);
                }

                // Apply keystroke to internal state
                state.apply_key(key);
                state.keystrokes += 1;

                // Check if drill objective is met
                if drill.check_success(&state) {
                    return Ok(DrillResult::Success {
                        keystrokes: state.keystrokes,
                        elapsed: state.started.elapsed(),
                    });
                }
            }
        }

        // Render current state via ratatui
        render_sim_frame(&state, &drill)?;
    }
}
```

### Code Sketch — Simplified Vim Buffer Operations

```rust
impl SimState {
    fn apply_key(&mut self, key: KeyEvent) {
        match self.mode {
            VimMode::Normal => self.handle_normal(key),
            VimMode::Insert => self.handle_insert(key),
            VimMode::Visual => self.handle_visual(key),
            _ => {}
        }
    }

    fn handle_normal(&mut self, key: KeyEvent) {
        // If there's a pending operator, the next motion completes it
        if let Some(op) = &self.pending_op {
            if let Some(range) = self.resolve_motion(key) {
                self.apply_operator(op.clone(), range);
                self.pending_op = None;
                return;
            }
        }

        match key.code {
            // --- Motions ---
            KeyCode::Char('h') => self.move_left(),
            KeyCode::Char('j') => self.move_down(),
            KeyCode::Char('k') => self.move_up(),
            KeyCode::Char('l') => self.move_right(),
            KeyCode::Char('w') => self.move_word_forward(),
            KeyCode::Char('b') => self.move_word_backward(),
            KeyCode::Char('e') => self.move_word_end(),
            KeyCode::Char('0') => self.cursor.1 = 0,
            KeyCode::Char('^') => self.move_first_nonblank(),
            KeyCode::Char('$') => self.move_end_of_line(),
            KeyCode::Char('f') => self.awaiting_char = Some(CharMotion::FindForward),
            KeyCode::Char('t') => self.awaiting_char = Some(CharMotion::TillForward),

            // --- Operators (set pending, wait for motion) ---
            KeyCode::Char('d') => self.pending_op = Some(Op::Delete),
            KeyCode::Char('c') => self.pending_op = Some(Op::Change),
            KeyCode::Char('y') => self.pending_op = Some(Op::Yank),

            // --- Shortcuts ---
            KeyCode::Char('x') => self.delete_char_at_cursor(),
            KeyCode::Char('p') => self.paste_after(),
            KeyCode::Char('P') => self.paste_before(),

            // --- Mode switches ---
            KeyCode::Char('i') => self.mode = VimMode::Insert,
            KeyCode::Char('a') => { self.move_right(); self.mode = VimMode::Insert; }
            KeyCode::Char('o') => { self.open_line_below(); self.mode = VimMode::Insert; }
            KeyCode::Char('v') => self.enter_visual(),
            KeyCode::Char('V') => self.enter_visual_line(),

            // --- Count prefix ---
            KeyCode::Char(c @ '1'..='9') => {
                self.pending_count = Some(c.to_digit(10).unwrap() as usize);
            }

            _ => {}
        }
    }

    fn handle_insert(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.mode = VimMode::Normal,
            KeyCode::Char(c) => self.insert_char(c),
            KeyCode::Backspace => self.delete_char_before_cursor(),
            KeyCode::Enter => self.insert_newline(),
            _ => {}
        }
    }
}
```


## Mode 2: PTY Mode

### How It Works

1. **Spawn**: `nix::pty::forkpty()` creates a pseudo-terminal pair (master/slave file descriptors). The child process (vim, bash, tmux, lazygit) runs on the slave side. It believes it's in a real terminal — full ncurses, color, raw mode support.

2. **Forward input**: The parent reads user keystrokes via crossterm, encodes them as ANSI escape sequences, and writes them to the PTY master fd. The child receives them as if typed on a real keyboard.

3. **Parse output**: The parent reads bytes from the PTY master fd (child's stdout), feeds them to `alacritty_terminal::Term` which maintains a screen grid (rows × cols of cells with characters, colors, attributes).

4. **Render**: The parent reads the `Term` grid and renders it as a ratatui widget — the user sees the real program output inside the drill app's UI.

5. **Verify**: The parent inspects the `Term` grid (screen state), filesystem (file contents), or external commands (git status) to check if the drill's success condition is met.

### Data Flow

```
User keystroke
    → crossterm::event::read()
    → encode_key_to_ansi()
    → write(pty_master_fd)
    → child process (vim/bash/tmux) processes it
    → child writes output to its stdout (slave PTY)
    → read(pty_master_fd)
    → alacritty_terminal::Term.parser.advance(bytes)
    → Term maintains screen grid
    → render grid to ratatui frame
    → verification engine reads grid to check success
```

### What It Covers

**Vim editing challenges** — "Delete all blank lines using `:g`"
- Spawn vim with a prepared file
- User solves the challenge in real vim
- Verify: compare file contents to expected after user saves and quits
- Modules: 3.2 (complex search/replace), 9.1–9.5 (macros, quickfix, :g, command-line)

**Git workflow drills** — "Squash the last 3 commits"
- Set up a git repo with specific commit history in a temp directory
- Spawn lazygit (or bash for CLI git drills)
- Verify: check `git log` output matches expected state
- Modules: 7 (git), 8.2–8.3 (lazygit workflows)

**Tmux management** — "Create a 3-pane layout: one on top, two side-by-side on bottom"
- Spawn tmux in the embedded PTY
- Verify: run `tmux list-panes -F '#{pane_width} #{pane_height}'` and check layout
- Modules: 4 (complex pane drills), 14 (tmux advanced)

**Multi-step workflows** — "Find all TODO comments and replace with FIXME"
- Spawn bash with a prepared project directory
- User uses any combination of tools (rg, sed, vim, etc.)
- Verify: check that all files contain FIXME instead of TODO
- Module: 16 (putting it all together)

### Code Sketch — PTY Spawn

```rust
use nix::pty::{forkpty, ForkptyResult};
use nix::unistd::{read, write, execvp};
use nix::sys::termios;
use std::ffi::CString;
use std::os::unix::io::RawFd;

struct PtySession {
    master: RawFd,
    child_pid: nix::unistd::Pid,
}

fn spawn_pty(cmd: &str, args: &[&str]) -> Result<PtySession> {
    let result = unsafe { forkpty(None, None)? };

    match result {
        ForkptyResult::Parent { child, master } => {
            Ok(PtySession {
                master,
                child_pid: child,
            })
        }
        ForkptyResult::Child => {
            // In child process: exec the real program
            let cmd_c = CString::new(cmd)?;
            let args_c: Vec<CString> = args
                .iter()
                .map(|a| CString::new(*a).unwrap())
                .collect();
            execvp(&cmd_c, &args_c)?;
            unreachable!()
        }
    }
}
```

### Code Sketch — PTY I/O Loop

```rust
use crossterm::event::{self, Event, KeyEvent};
use nix::poll::{poll, PollFd, PollFlags};
use std::os::unix::io::BorrowedFd;

fn run_pty_drill(session: &PtySession, drill: &PtyDrill) -> Result<DrillResult> {
    let mut term = alacritty_terminal::Term::new(/* config, size */);
    let mut buf = [0u8; 4096];

    loop {
        // Poll both stdin (user input) and PTY master (child output)
        let stdin_fd = PollFd::new(
            unsafe { BorrowedFd::borrow_raw(0) },
            PollFlags::POLLIN,
        );
        let pty_fd = PollFd::new(
            unsafe { BorrowedFd::borrow_raw(session.master) },
            PollFlags::POLLIN,
        );
        poll(&mut [stdin_fd, pty_fd], 50 /* ms timeout */)?;

        // Handle user input → forward to child
        if stdin_fd.revents().contains(PollFlags::POLLIN) {
            if let Event::Key(key) = event::read()? {
                // Ctrl+Q is our escape hatch (never forwarded to child)
                if is_quit_key(&key) {
                    kill_child(session)?;
                    return Ok(DrillResult::Quit);
                }

                let bytes = encode_key_to_ansi(&key);
                write(session.master, &bytes)?;
            }
        }

        // Handle child output → feed to terminal emulator
        if pty_fd.revents().contains(PollFlags::POLLIN) {
            let n = read(session.master, &mut buf)?;
            if n == 0 {
                // Child exited
                break;
            }
            // Feed raw bytes to terminal emulator for parsing
            term.parser.advance(&buf[..n]);
        }

        // Render the terminal grid via ratatui
        render_pty_frame(&term, &drill)?;

        // Check drill success
        match &drill.success_condition {
            SuccessCondition::ScreenContains(text) => {
                if screen_contains(&term, text) {
                    return Ok(DrillResult::Success { /* ... */ });
                }
            }
            SuccessCondition::FileMatches { path, expected } => {
                if std::fs::read_to_string(path).ok().as_deref() == Some(expected) {
                    return Ok(DrillResult::Success { /* ... */ });
                }
            }
            SuccessCondition::ChildExited => {
                // Already handled by n == 0 above
            }
        }
    }

    // Child exited — do final verification
    drill.verify_after_exit()
}
```

### Code Sketch — Screen State Verification

```rust
/// Read text from the terminal emulator's screen grid
fn extract_screen_text(term: &alacritty_terminal::Term) -> String {
    let mut text = String::new();
    let grid = term.grid();
    for row in grid.display_iter() {
        for cell in row {
            text.push(cell.c);
        }
        text.push('\n');
    }
    text
}

/// Check if specific text appears at a grid position
fn text_at(term: &alacritty_terminal::Term, row: usize, col: usize, expected: &str) -> bool {
    let grid = term.grid();
    let line = &grid[row];
    let actual: String = (col..col + expected.len())
        .map(|c| line[c].c)
        .collect();
    actual == expected
}

/// Check cursor position
fn cursor_at(term: &alacritty_terminal::Term, row: usize, col: usize) -> bool {
    let cursor = term.cursor();
    cursor.point.line.0 == row && cursor.point.column.0 == col
}

/// Check if screen contains text anywhere
fn screen_contains(term: &alacritty_terminal::Term, text: &str) -> bool {
    extract_screen_text(term).contains(text)
}
```

### PTY Gotchas

**Window resize** — When the user's terminal resizes, the app must:
1. Detect resize via `crossterm::event::Event::Resize(w, h)`
2. Call `ioctl(master_fd, TIOCSWINSZ, &winsize)` to update the PTY size
3. The child process receives `SIGWINCH` and adapts

```rust
Event::Resize(width, height) => {
    let ws = nix::pty::Winsize {
        ws_row: height,
        ws_col: width,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    unsafe {
        nix::libc::ioctl(session.master, nix::libc::TIOCSWINSZ, &ws);
    }
    // Also resize the terminal emulator grid
    term.resize(/* new size */);
}
```

**Signal handling** — In raw mode, Ctrl+C is just a keystroke (byte `0x03`), not a signal. The app must forward it to the child:
```rust
KeyCode::Char('c') if modifiers == KeyModifiers::CONTROL => {
    write(session.master, &[0x03])?; // ETX byte
}
```

**Cleanup** — If the parent crashes, the child PTY process becomes orphan. Install signal handlers:
```rust
// On SIGTERM/SIGINT, kill child before exiting
signal_hook::flag::register(signal_hook::consts::SIGTERM, /* cleanup */)?;
```

**UTF-8 split reads** — Multi-byte UTF-8 characters may arrive split across two `read()` calls. `alacritty_terminal` handles this internally with its parser state machine.

**I/O polling** — Never block on just the PTY or just stdin. Use `nix::poll::poll()` or `mio` to poll both simultaneously, otherwise the UI freezes.


## Drill Definition Format

Drills are defined in TOML files, one per module or grouped by section.

### Simulation Drill Example

```toml
[[drill]]
id = "vim-motion-w"
module = "2.1"
title = "Word Forward Motion"
mode = "simulation"
difficulty = 1

[drill.setup]
buffer = """
The quick brown fox jumps over the lazy dog.
Pack my box with five dozen liquor jugs.
"""
cursor = [0, 0]

[drill.objective]
description = "Move to the start of 'brown'"
success = { cursor_at = [0, 10] }
optimal_keystrokes = 2

[drill.hints]
1 = "Use 'w' to move forward by one word"
2 = "You can prefix with a count: '2w'"
```

### PTY Drill Example

```toml
[[drill]]
id = "vim-edit-delete-blank-lines"
module = "9.5"
title = "Delete Blank Lines with :g"
mode = "pty"
difficulty = 3

[drill.setup]
command = "vim"
args = ["+set noswapfile", "/tmp/dril/drill.txt"]
initial_file_content = """
line one

line two


line three
"""
initial_file_path = "/tmp/dril/drill.txt"

[drill.objective]
description = "Delete all blank lines from the file, then save and quit"
success = { file_matches = "line one\nline two\nline three\n" }
optimal_keystrokes = 13

[drill.hints]
1 = "The :g command executes a command on all lines matching a pattern"
2 = "An empty line matches the pattern ^$"
3 = "Try :g/^$/d then :wq"
```

### Git Drill Example

```toml
[[drill]]
id = "git-interactive-rebase-squash"
module = "7.3"
title = "Squash Last 3 Commits"
mode = "pty"
difficulty = 3

[drill.setup]
command = "bash"
args = []
# Script that creates a git repo with 5 commits, then drops user into shell
setup_script = """
cd /tmp && rm -rf dril_git && mkdir dril_git && cd dril_git
git init && git commit --allow-empty -m "initial"
echo "a" > file.txt && git add . && git commit -m "add a"
echo "b" >> file.txt && git add . && git commit -m "add b"
echo "c" >> file.txt && git add . && git commit -m "add c"
echo "Ready. Squash the last 3 commits into one."
"""

[drill.objective]
description = "Squash the last 3 commits into a single commit"
success = { command_output = { cmd = "git -C /tmp/dril_git rev-list --count HEAD", expected = "2" } }
optimal_keystrokes = 30

[drill.hints]
1 = "Use git rebase -i HEAD~3"
2 = "Change 'pick' to 'squash' (or 's') for the 2nd and 3rd commits"
3 = "Save the rebase plan, then edit the combined commit message"
```

### Drill Data Structure (Rust)

```rust
#[derive(Deserialize)]
struct Drill {
    id: String,
    module: String,
    title: String,
    mode: DrillMode,
    difficulty: u8,
    setup: DrillSetup,
    objective: DrillObjective,
    hints: BTreeMap<u8, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum DrillMode {
    Simulation,
    Pty,
}

#[derive(Deserialize)]
struct DrillSetup {
    // Simulation mode fields
    buffer: Option<String>,
    cursor: Option<[usize; 2]>,
    // PTY mode fields
    command: Option<String>,
    args: Option<Vec<String>>,
    setup_script: Option<String>,
    initial_file_content: Option<String>,
    initial_file_path: Option<String>,
}

#[derive(Deserialize)]
struct DrillObjective {
    description: String,
    success: SuccessCondition,
    optimal_keystrokes: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SuccessCondition {
    CursorAt([usize; 2]),
    BufferEquals(String),
    KeystrokeMatch(String),
    FileMatches(String),
    ScreenContains(String),
    CommandOutput { cmd: String, expected: String },
}
```


## Module-to-Mode Mapping

| Module | Primary Mode | Rationale |
|--------|-------------|-----------|
| 1. Shell Foundations | Simulation | Keystroke recognition (Ctrl+A, Ctrl+R, etc.) |
| 2. Vim Core Motions | Simulation | Cursor movement on static text buffer |
| 3. Vim Editing Power | **Both** | Simple operators → Sim. Complex search/replace → PTY |
| 4. Tmux Fundamentals | **Both** | Key recognition → Sim. Pane management → PTY |
| 5. fd/fzf/zoxide | Simulation | Command flag recall quizzes |
| 6. rg/bat/eza | Simulation | Command flag recall quizzes |
| 7. Git Fundamentals | PTY | Real git repo manipulation required |
| 8. Lazygit | **Both** | Key recall → Sim. Workflows → PTY |
| 9. Vim Advanced | PTY | Macros, quickfix, :g need real vim |
| 10. Vim Plugins Nav | Simulation | Keybinding recall |
| 11. Vim Plugins LSP | Simulation | Keybinding recall |
| 12. Git in Vim | PTY | Fugitive/gitsigns need real nvim + git repo |
| 13. File Managers | PTY | Real yazi/ranger interaction |
| 14. Tmux Advanced | PTY | Real tmux config and plugin usage |
| 15. Shell Scripting | Simulation | Concept recall, syntax quizzes |
| 16. Workflows | PTY | Multi-tool real-world scenarios |


## Scoring and Verification

### Verification by Mode

**Simulation mode:**
- **Keystroke match**: Did the user press the exact expected key?
- **Cursor position**: Is the cursor at the target position?
- **Buffer state**: Does the internal buffer match the expected text?
- **Multiple solutions**: Accept any valid solution, track keystrokes vs optimal

**PTY mode:**
- **Screen state**: Read the `alacritty_terminal` grid, check for expected text/cursor
- **File diff**: Compare output file to expected content (vim editing drills)
- **Command output**: Run a verification command, check stdout (git drills)
- **Filesystem**: Check if expected files/directories were created or modified
- **Process exit**: Did the child exit with expected code?

### Scoring Model

- **Stars (1–3)**: Based on keystroke efficiency vs optimal solution
  - 3 stars: within 1.2x optimal keystrokes
  - 2 stars: within 2x optimal keystrokes
  - 1 star: completed (any keystroke count)
- **Time tracking**: Record completion time for personal bests
- **Streak counter**: Consecutive 3-star completions
- **Spaced repetition**: Drills the user struggled with (1 star, multiple attempts) resurface more frequently


## UI Layout

### Simulation Mode UI

```
┌─ Module 2.1: Word Motions ──────────── Drill 3/12 ─ ★★☆ ─┐
│                                                             │
│  Move cursor to the start of "brown"                        │
│                                                             │
│  ┌─────────────────────────────────────────────────────┐    │
│  │                                                     │    │
│  │  The quick brown fox jumps over the lazy dog.       │    │
│  │  █                ▲                                 │    │
│  │  cursor           target                            │    │
│  │                                                     │    │
│  └─────────────────────────────────────────────────────┘    │
│                                                             │
│  Keystrokes: 0  │  Optimal: 2  │  [?] Hint  │  [Ctrl+Q]   │
└─────────────────────────────────────────────────────────────┘
```

### PTY Mode UI

```
┌─ Module 9.5: Command-Line Power ───── Drill 2/8 ── ★☆☆ ──┐
│  Delete all blank lines, then :wq                           │
│  ┌─────────────────────────────────────────────────────┐    │
│  │                                                     │    │
│  │  1 line one                                         │    │
│  │  2                                                  │    │
│  │  3 line two                                         │    │
│  │  4                                                  │    │
│  │  5                                                  │    │
│  │  6 line three                                       │    │
│  │  ~                                                  │    │
│  │  ~                                                  │    │
│  │  "drill.txt" 6L, 42B                                │    │
│  │                            ← real vim output        │    │
│  └─────────────────────────────────────────────────────┘    │
│                                                             │
│  [?] Hint (1/3)  │  [Ctrl+Q] Quit drill                    │
└─────────────────────────────────────────────────────────────┘
```

The center area is the embedded terminal showing real vim. The objective bar at the top and status bar at the bottom are rendered by the drill app.


## Tech Stack

| Component | Crate | Purpose |
|-----------|-------|---------|
| TUI framework | `ratatui` | Widget rendering, layout, frames |
| Terminal backend | `crossterm` | Raw mode, keystroke capture, resize events |
| PTY management | `nix` | `forkpty`, `ioctl(TIOCSWINSZ)`, signal handling |
| Terminal emulation | `alacritty_terminal` | Parse ANSI output into screen grid |
| Drill definitions | `serde` + `toml` | Deserialize TOML drill files |
| Progress storage | `directories` + `serde_json` | XDG-compliant paths, JSON persistence |
| I/O multiplexing | `mio` or `polling` | Poll PTY master fd + stdin simultaneously |


## Implementation Phases

### Phase 1 — Simulation MVP
- ratatui app skeleton: module selection menu → drill selection → drill runner
- Simulation engine: buffer state, cursor, basic vim motions (hjkl, w/b/e, 0/$, f/t, gg/G)
- Keystroke recognition drill type (press-the-key)
- TOML drill loader
- Modules 1 (shell readline) + 2 (vim motions) fully drillable
- Progress saved to `~/.local/share/dril/progress.json`

### Phase 2 — Simulation Expansion
- Vim operators (d/c/y) + text objects in simulation engine
- Visual mode simulation (v, V, Ctrl+V)
- Recall/quiz drill type
- Modules 3 (partial), 4 (key recognition), 5–6, 10–11, 15 drillable
- Scoring system: stars, time, streak counter

### Phase 3 — PTY Integration
- PTY spawn via `nix::pty::forkpty`
- `alacritty_terminal` integration for output parsing
- Embedded terminal ratatui widget
- Vim editing challenge drills (real vim, file diff verification)
- Window resize handling
- Modules 3 (complex drills), 9 (vim advanced) drillable

### Phase 4 — Full PTY + Polish
- Git repo scaffolding for git/lazygit drills
- Tmux pane state verification
- Modules 7, 8 (workflows), 12–14, 16 drillable
- Spaced repetition algorithm
- Progress dashboard with per-module completion stats
