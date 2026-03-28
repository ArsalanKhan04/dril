# dril

A fast, terminal-based drill app for building muscle memory with vim, tmux, bash, lazygit, and other Linux power-user tools. Think [keybr.com](https://www.keybr.com) but for your terminal workflow.

```
┌─ Module 2.1: Word Motions ──────────── Drill 3/12 ─ ★★☆ ─┐
│                                                             │
│  Move cursor to the start of "brown"                        │
│                                                             │
│  ┌─────────────────────────────────────────────────────┐    │
│  │  The quick brown fox jumps over the lazy dog.       │    │
│  │  █                ▲                                 │    │
│  │  cursor           target                            │    │
│  └─────────────────────────────────────────────────────┘    │
│                                                             │
│  Keystrokes: 0  │  Optimal: 2  │  [?] Hint  │  [Ctrl+Q]   │
└─────────────────────────────────────────────────────────────┘
```

## Features

- **Two drill types**: keystroke recognition ("press Ctrl+W") and vim motion challenges (navigate to a target in a text buffer)
- **Vim motion simulator**: 20+ motions implemented — hjkl, w/W/b/B/e/E, f/F/t/T, ;/,, 0/^/$, gg/G, {/}, %, Ctrl+D/U
- **Progressive hints**: press `?` to reveal hints one at a time — the last hint gives the answer
- **Star scoring**: 3 stars if you're within 1.2x optimal keystrokes, 2 stars within 2x, 1 star for completion
- **Progress tracking**: your best scores persist across sessions
- **Vim-style navigation**: j/k to navigate menus, Enter to select, Esc to go back

## Modules

| Module | Topics | Drill Type |
|--------|--------|------------|
| 1. Shell Foundations | Readline shortcuts (Ctrl+A/E/W/U/K/Y/R/L/Z, Alt+B/F/D) | Keystroke |
| 2. Vim Core Motions | Character, word, line, file, paragraph motions | Motion |

More modules planned — see the [curriculum](content.md) for the full 16-module roadmap covering tmux, git, lazygit, ripgrep, fzf, zoxide, and more.

## Installation

### Requirements

- Linux or macOS
- Rust toolchain (1.75+)

### Install Rust (if needed)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Build from source

```bash
git clone https://github.com/YOUR_USERNAME/dril.git
cd dril
cargo build --release
```

The binary is at `target/release/dril`.

### Run

Run from the project root (drill definitions are loaded from `./drills/`):

```bash
cargo run --release
```

Or copy the binary and data files together:

```bash
mkdir -p ~/.local/bin/dril-data
cp target/release/dril ~/.local/bin/
cp -r drills/ content/ ~/.local/bin/dril-data/
cd ~/.local/bin/dril-data && ~/.local/bin/dril
```

## Usage

```
j / k / ↑ / ↓    Navigate menus
Enter             Select module or drill
Esc               Go back
?                 Reveal next hint (during a drill)
Ctrl+Q            Quit
```

During **keystroke drills**: press the key combination shown in the objective.

During **motion drills**: use vim motions to move the cursor (white block) to the target (yellow highlight). Any valid solution is accepted — efficiency is scored by keystroke count.

## Progress

Your progress is saved automatically to:

```
~/.local/share/dril/progress.json
```

This tracks best stars, best keystroke count, and number of attempts per drill.

## Project Structure

```
dril/
├── src/
│   ├── main.rs              # terminal setup, panic-safe teardown
│   ├── app.rs               # app state, screen routing, event loop
│   ├── drill/               # drill loading, types, execution
│   ├── sim/                  # vim motion simulator (state + 20+ motions)
│   ├── ui/                   # ratatui rendering (menus, drills, intros)
│   └── progress/             # JSON-based progress persistence
├── drills/                   # TOML drill definitions
│   ├── module01_shell.toml
│   └── module02_vim_motions.toml
├── content/                  # markdown intro/guide content per module
├── content.md                # full 16-module curriculum design
└── design.md                 # architecture and hybrid teaching approach
```

## Adding Drills

Drills are defined in TOML. Two types:

**Keystroke drill** — user must press the exact key combination:

```toml
[[drill]]
id = "shell-ctrl-a"
module = "1.1"
title = "Beginning of Line"
mode = "simulation"
drill_type = "keystroke"
difficulty = 1

[drill.objective]
description = "Press the key to move cursor to the beginning of the line"
answer_display = "Ctrl+A"

[drill.success]
keystroke = { code = "Char", char = "a", modifiers = ["Control"] }

[drill.hints]
1 = "This is a readline shortcut"
2 = "It uses the Ctrl modifier"
3 = "Ctrl+A"
```

**Motion drill** — user navigates a text buffer to reach a target position:

```toml
[[drill]]
id = "vim-w-motion"
module = "2.1"
title = "Word Forward"
mode = "simulation"
drill_type = "motion"
difficulty = 1

[drill.setup]
buffer = "The quick brown fox jumps over the lazy dog."
cursor = [0, 0]

[drill.objective]
description = "Move to the start of 'brown'"
optimal_keystrokes = 2

[drill.success]
cursor_at = [0, 10]

[drill.hints]
1 = "Use 'w' to move forward by one word"
2 = "You can prefix with a count: '2w'"
```

## Roadmap

- [ ] Vim operators (d/c/y) + text objects in simulation
- [ ] Visual mode simulation
- [ ] Embedded PTY mode for real vim/tmux/lazygit drills
- [ ] Modules 3-16 (tmux, git, lazygit, ripgrep, fzf, zoxide, file managers)
- [ ] Spaced repetition for drills you struggle with
- [ ] Progress dashboard with per-module stats

See [design.md](design.md) for the full hybrid architecture plan.

## License

MIT
