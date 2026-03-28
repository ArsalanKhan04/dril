# Linux Power-User Tools Curriculum

## Module 1: Shell Foundations

### 1.1 Readline Navigation
- `Ctrl+A` — Move cursor to beginning of line
- `Ctrl+E` — Move cursor to end of line
- `Ctrl+W` — Delete word backward (to previous whitespace)
- `Ctrl+U` — Delete from cursor to beginning of line
- `Ctrl+K` — Delete from cursor to end of line
- `Ctrl+Y` — Yank (paste) last killed text
- `Alt+B` — Move cursor backward one word
- `Alt+F` — Move cursor forward one word
- `Ctrl+L` — Clear the screen, keep current line
- `Ctrl+B` — Move cursor backward one character
- `Ctrl+F` — Move cursor forward one character
- `Alt+D` — Delete word forward

### 1.2 History and Recall
- `Ctrl+R` — Reverse incremental search through history
- `!!` — Repeat last command
- `!$` — Last argument of previous command
- `!^` — First argument of previous command
- `Alt+.` — Cycle through last arguments of previous commands
- `HISTSIZE` / `HISTFILESIZE` — Configure history size in .bashrc/.zshrc

### 1.3 Expansion and Redirection
- `{a,b,c}` — Brace expansion (generates multiple strings)
- `{1..10}` — Sequence brace expansion
- `cmd1 | cmd2` — Pipe stdout of cmd1 to stdin of cmd2
- `>` — Redirect stdout to file (overwrite)
- `>>` — Redirect stdout to file (append)
- `2>` — Redirect stderr to file
- `&>` — Redirect both stdout and stderr to file
- `<(cmd)` — Process substitution (treat command output as file)
- `$(cmd)` — Command substitution (embed command output)

### 1.4 Job Control and Environment
- `Ctrl+Z` — Suspend current foreground process
- `bg` — Resume suspended process in background
- `fg` — Bring background process to foreground
- `jobs` — List background and suspended jobs
- `cmd &` — Run command in background
- `alias name='cmd'` — Create command alias
- `export VAR=value` — Set environment variable
- `.bashrc` / `.zshrc` — Shell configuration files loaded on startup


## Module 2: Vim Core Motions

### 2.1 Character and Word Motions
- `h` — Move cursor left
- `j` — Move cursor down
- `k` — Move cursor up
- `l` — Move cursor right
- `w` — Move forward to start of next word
- `W` — Move forward to start of next WORD (whitespace-delimited)
- `b` — Move backward to start of previous word
- `B` — Move backward to start of previous WORD
- `e` — Move forward to end of current/next word
- `E` — Move forward to end of current/next WORD
- `f{char}` — Jump forward to next occurrence of {char} on line
- `F{char}` — Jump backward to previous occurrence of {char} on line
- `t{char}` — Jump forward to just before {char} on line
- `T{char}` — Jump backward to just after {char} on line
- `;` — Repeat last f/F/t/T motion forward
- `,` — Repeat last f/F/t/T motion backward

### 2.2 Line and File Motions
- `0` — Move to first column of line
- `^` — Move to first non-blank character of line
- `$` — Move to end of line
- `gg` — Move to first line of file
- `G` — Move to last line of file
- `{count}G` — Move to specific line number
- `H` — Move to top of visible screen
- `M` — Move to middle of visible screen
- `L` — Move to bottom of visible screen
- `Ctrl+D` — Scroll down half a page
- `Ctrl+U` — Scroll up half a page
- `Ctrl+F` — Scroll down a full page
- `Ctrl+B` — Scroll up a full page
- `%` — Jump to matching bracket/parenthesis/brace
- `{` — Move to previous blank line (paragraph boundary)
- `}` — Move to next blank line (paragraph boundary)

### 2.3 Operators and Grammar
- `d` — Delete operator (combine with motion: `dw`, `d$`, `d0`)
- `c` — Change operator (delete and enter insert mode: `cw`, `c$`)
- `y` — Yank (copy) operator (combine with motion: `yw`, `y$`)
- `>` — Indent operator (combine with motion: `>>`, `>j`)
- `<` — Unindent operator (combine with motion: `<<`, `<k`)
- `.` — Repeat last change (the dot command)
- `{count}{operator}{motion}` — Counts multiply (e.g., `3dw` deletes 3 words)
- `dd` — Delete entire line
- `cc` — Change entire line
- `yy` — Yank entire line
- `D` — Delete from cursor to end of line
- `C` — Change from cursor to end of line
- `p` — Paste after cursor
- `P` — Paste before cursor
- `J` — Join current line with line below
- `x` — Delete character under cursor
- `r{char}` — Replace character under cursor with {char}
- `~` — Toggle case of character under cursor

### 2.4 Text Objects
- `iw` — Inner word (just the word)
- `aw` — A word (word plus surrounding space)
- `iW` — Inner WORD (whitespace-delimited)
- `aW` — A WORD (plus surrounding space)
- `is` — Inner sentence
- `as` — A sentence (plus trailing space)
- `ip` — Inner paragraph
- `ap` — A paragraph (plus trailing blank line)
- `i"` — Inner double-quoted string
- `a"` — A double-quoted string (including quotes)
- `i'` — Inner single-quoted string
- `a'` — A single-quoted string (including quotes)
- `i)` / `i(` / `ib` — Inner parentheses
- `a)` / `a(` / `ab` — A parentheses block (including parens)
- `i]` / `i[` — Inner square brackets
- `a]` / `a[` — A square bracket block
- `i}` / `i{` / `iB` — Inner curly braces
- `a}` / `a{` / `aB` — A curly brace block
- `it` — Inner HTML/XML tag content
- `at` — A tag block (including tags)
- `i>` / `i<` — Inner angle brackets
- `a>` / `a<` — An angle bracket block

### 2.5 Insert Mode Essentials
- `i` — Insert before cursor
- `I` — Insert at first non-blank character of line
- `a` — Append after cursor
- `A` — Append at end of line
- `o` — Open new line below and enter insert mode
- `O` — Open new line above and enter insert mode
- `Ctrl+O` — Execute one normal mode command, then return to insert mode
- `Ctrl+W` — Delete word backward (in insert mode)
- `Ctrl+U` — Delete to start of line (in insert mode)
- `Ctrl+R {reg}` — Paste from register while in insert mode


## Module 3: Vim Editing Power

### 3.1 Visual Mode
- `v` — Enter character-wise visual mode
- `V` — Enter line-wise visual mode
- `Ctrl+V` — Enter block (column) visual mode
- `{visual selection}{operator}` — Apply operator to selection (e.g., `vwd`, `Vy`)
- `I` in block mode — Insert text at start of each selected line
- `A` in block mode — Append text at end of each selected line
- `gv` — Reselect last visual selection
- `o` — Move to other end of visual selection
- `u` / `U` — Lowercase / uppercase visual selection
- `>` / `<` — Indent / unindent visual selection

### 3.2 Search and Replace
- `/pattern` — Search forward for pattern
- `?pattern` — Search backward for pattern
- `n` — Jump to next search match
- `N` — Jump to previous search match
- `*` — Search forward for word under cursor
- `#` — Search backward for word under cursor
- `:s/old/new/` — Substitute first match on current line
- `:s/old/new/g` — Substitute all matches on current line
- `:%s/old/new/g` — Substitute all matches in entire file
- `:%s/old/new/gc` — Substitute all with confirmation prompt
- `\v` — Very magic mode (regex without excessive escaping)
- `&` — Repeat last substitution on current line

### 3.3 Registers
- `""` — Unnamed register (default for d, c, y, p)
- `"a` – `"z` — Named registers (store with `"ay`, retrieve with `"ap`)
- `"A` – `"Z` — Append to named register (e.g., `"Ayy` appends line to reg a)
- `"0` — Yank register (always holds last yank, unaffected by deletes)
- `"+` — System clipboard register (X11 clipboard on Linux)
- `"*` — Primary selection register (middle-click paste on Linux)
- `"_` — Black hole register (delete without storing)
- `"/` — Last search pattern register
- `":` — Last command-line command register
- `:registers` — View contents of all registers

### 3.4 Marks and Jumps
- `m{a-z}` — Set a local mark at cursor position
- `m{A-Z}` — Set a global mark (works across files)
- `'{mark}` — Jump to the line of mark
- `` `{mark} `` — Jump to exact position of mark
- `''` — Jump back to line of previous position
- ` `` ` — Jump back to exact previous position
- `Ctrl+O` — Jump to older position in jump list
- `Ctrl+I` — Jump to newer position in jump list
- `` `. `` — Jump to position of last edit
- `:marks` — List all marks


## Module 4: Tmux Fundamentals

### 4.1 Sessions
- `tmux new -s name` — Create a new named session
- `tmux attach -t name` — Attach to an existing session
- `tmux ls` — List all sessions
- `prefix + d` — Detach from current session
- `prefix + $` — Rename current session
- `prefix + s` — Interactive session picker
- `tmux kill-session -t name` — Destroy a session

### 4.2 Windows
- `prefix + c` — Create a new window
- `prefix + n` — Move to next window
- `prefix + p` — Move to previous window
- `prefix + {0-9}` — Jump to window by number
- `prefix + ,` — Rename current window
- `prefix + &` — Kill current window (with confirmation)
- `prefix + w` — Interactive window/session picker
- `prefix + l` — Toggle to last active window

### 4.3 Panes
- `prefix + %` — Split pane vertically (left/right)
- `prefix + "` — Split pane horizontally (top/bottom)
- `prefix + arrow` — Navigate to pane in direction
- `prefix + z` — Toggle zoom (fullscreen) on current pane
- `prefix + x` — Kill current pane
- `prefix + {` — Swap current pane with previous
- `prefix + }` — Swap current pane with next
- `prefix + space` — Cycle through pane layouts
- `prefix + o` — Rotate to next pane
- `prefix + q` — Show pane numbers (press number to jump)
- `prefix + !` — Convert current pane into a new window

### 4.4 Copy Mode and Scrollback
- `prefix + [` — Enter copy mode (scrollback/selection)
- `hjkl` / arrow keys — Navigate in copy mode
- `Space` — Start selection in copy mode (vi mode)
- `Enter` — Copy selection and exit copy mode
- `prefix + ]` — Paste from tmux buffer
- `/` / `?` — Search forward/backward in copy mode
- `q` — Exit copy mode


## Module 5: File Discovery and Navigation

### 5.1 fd — Fast File Finding
- `fd pattern` — Search for files matching pattern recursively
- `fd -e ext` — Filter by file extension (e.g., `fd -e rs`)
- `fd -t f` — Find only files
- `fd -t d` — Find only directories
- `fd -H` — Include hidden files and directories
- `fd -g 'glob'` — Use glob pattern instead of regex
- `fd -d N` — Limit search to N directory levels deep
- `fd -x cmd {}` — Execute command for each result
- `fd -X cmd` — Execute command once with all results as arguments

### 5.2 fzf — Fuzzy Finding
- `Ctrl+T` — Fuzzy find files in current directory (shell integration)
- `Ctrl+R` — Fuzzy search command history (shell integration)
- `Alt+C` — Fuzzy change directory (shell integration)
- `cmd | fzf` — Pipe any list into fzf for interactive filtering
- `fzf --preview 'bat {}'` — Show file preview while selecting
- `fzf --multi` / `Tab` — Enable multi-select with Tab key
- `FZF_DEFAULT_COMMAND` — Configure default file listing command
- `FZF_DEFAULT_OPTS` — Configure default fzf options (height, layout, border)

### 5.3 zoxide — Smart Directory Jumping
- `z partial` — Jump to best matching directory (e.g., `z proj`)
- `z -` — Jump to previous directory
- `zi` — Interactive directory selection with fzf
- Frecency algorithm — Ranks by combination of frequency and recency of visits


## Module 6: Search and Viewing

### 6.1 Ripgrep (rg) — Content Search
- `rg pattern` — Search recursively in current directory
- `rg pattern path/` — Search in specific directory
- `rg -t type pattern` — Filter by file type (e.g., `rg -tpy func`)
- `rg -g 'glob' pattern` — Filter by glob pattern (e.g., `rg -g '*.js' func`)
- `rg -g '!glob' pattern` — Exclude files matching glob
- `rg -i pattern` — Case-insensitive search
- `rg -w pattern` — Match whole words only
- `rg -C N pattern` — Show N lines of context around matches
- `rg -l pattern` — Show only filenames with matches
- `rg -U pattern` — Enable multiline matching
- `rg -P pattern` — Use PCRE2 regex engine (lookahead, backreferences)
- `rg -r 'replacement' pattern` — Preview replacements without modifying files
- `.rgignore` — Per-directory ignore file for ripgrep

### 6.2 bat — Syntax-Highlighted File Viewing
- `bat file` — View file with syntax highlighting and line numbers
- `bat -l lang` — Force specific language for highlighting
- `bat --style=numbers,grid` — Customize display elements
- `bat -d` — Show only lines that differ from git index (diff mode)

### 6.3 eza — Modern Directory Listing
- `eza -l` — Long listing with colors and metadata
- `eza --git` — Show git status for each file
- `eza -T` — Tree view of directory hierarchy
- `eza --icons` — Display file type icons


## Module 7: Git Fundamentals

### 7.1 Commit Crafting
- `git add -p` — Interactively stage hunks (patch mode)
- `git commit --amend` — Modify the most recent commit
- `git commit --fixup=SHA` — Create a fixup commit targeting a specific commit
- `git rebase -i --autosquash` — Automatically reorder and apply fixup commits
- `git stash` — Temporarily save uncommitted changes
- `git stash pop` — Reapply and remove most recent stash
- `git stash -p` — Interactively select hunks to stash

### 7.2 History Navigation
- `git log --oneline --graph` — Compact commit history with branch graph
- `git reflog` — View all HEAD movements (safety net for recovery)
- `git bisect start` — Begin binary search for a bug-introducing commit
- `git bisect good SHA` / `git bisect bad SHA` — Mark commits during bisect
- `git bisect run script.sh` — Automate bisect with a test script
- `git bisect reset` — End bisect session
- `git blame file` — Show who last modified each line
- `git show SHA` — Show commit details and diff
- `git diff --staged` — Show changes staged for next commit

### 7.3 Branch Operations
- `git cherry-pick SHA` — Apply a specific commit onto current branch
- `git rebase -i HEAD~N` — Interactive rebase for last N commits
- `pick` — Use commit as-is (interactive rebase)
- `reword` — Edit commit message (interactive rebase)
- `squash` — Meld into previous commit, keep both messages
- `fixup` — Meld into previous commit, discard this message
- `drop` — Remove commit entirely (interactive rebase)
- `git worktree add path branch` — Check out branch in a separate directory
- `git worktree list` — Show all active worktrees
- `git worktree remove path` — Remove a worktree
- `git merge --no-ff branch` — Merge with explicit merge commit

### 7.4 Diff Tools
- `git config core.pager delta` — Set delta as the default git pager
- `delta --side-by-side` — Side-by-side diff view
- `delta --list-themes` — Browse available delta themes
- `git config diff.external difft` — Set difftastic as external diff tool
- Difftastic — Understands code structure, ignores formatting-only changes


## Module 8: Lazygit

### 8.1 Navigation and Staging
- `1` – `5` — Switch between panels (Status, Files, Branches, Commits, Stash)
- `h` / `l` — Navigate between panels
- `j` / `k` — Move up/down within a panel
- `Space` — Stage or unstage file
- `a` — Stage or unstage all files
- `Enter` — Expand file to view individual hunks/lines
- Stage individual lines — Select lines within a hunk to partially stage

### 8.2 Commits and Branches
- `c` — Create a commit with staged changes
- `A` — Amend the last commit with staged changes
- `f` — Fixup commit (select target commit, press `f` on file)
- `n` — Create a new branch
- `Space` — Check out selected branch
- `M` — Merge selected branch into current
- `r` — Rebase current branch onto selected
- Cherry-pick — Copy commits with `c`, paste with `v` on target branch

### 8.3 Advanced Operations
- Interactive rebase — Visually reorder, squash, fixup commits in commit panel
- `s` — Stash all changes
- `Space` on stash — Apply selected stash entry
- `w` — Worktree management from branches panel
- Custom patches — Extract, split, or reverse-apply patches from commits
- `@` — Open command log to review all git operations
- `/` — Filter items in current panel
- `Ctrl+Z` — Undo last git operation
- Custom commands — Configure project-specific commands in lazygit config


## Module 9: Vim Advanced Workflows

### 9.1 Macros
- `q{a-z}` — Start recording macro into register
- `q` — Stop recording macro
- `@{a-z}` — Execute macro from register
- `@@` — Replay last executed macro
- `{count}@{a-z}` — Execute macro N times (e.g., `10@a`)
- Recursive macros — Macro calls itself (`qaqq @aq`) to repeat until error
- `:let @a = '...'` — Edit macro contents via register

### 9.2 Windows, Buffers, and Tabs
- `:split` / `Ctrl+W s` — Horizontal split
- `:vsplit` / `Ctrl+W v` — Vertical split
- `Ctrl+W h/j/k/l` — Navigate to split in direction
- `Ctrl+W H/J/K/L` — Move current split to far edge
- `Ctrl+W =` — Equalize all split sizes
- `Ctrl+W _` — Maximize current split height
- `Ctrl+W |` — Maximize current split width
- `:bn` / `:bp` — Next / previous buffer
- `:bd` — Delete (close) current buffer
- `:ls` — List all open buffers
- `Ctrl+^` — Toggle between current and alternate buffer
- `:tabnew` — Open new tab
- `gt` / `gT` — Next / previous tab

### 9.3 Quickfix and Location List
- `:copen` — Open the quickfix window
- `:cclose` — Close the quickfix window
- `:cn` / `:cp` — Jump to next / previous quickfix entry
- `:cfirst` / `:clast` — Jump to first / last quickfix entry
- `:cdo cmd` — Execute command on each quickfix entry (e.g., `:cdo s/old/new/g`)
- `:cfdo cmd` — Execute command on each file in quickfix list
- `:grep pattern` — Populate quickfix with grep results
- `:vimgrep /pattern/ **/*` — Populate quickfix with vimgrep results
- `:lopen` — Open location list (buffer-local variant of quickfix)

### 9.4 Undo Tree and Folding
- `u` — Undo last change
- `Ctrl+R` — Redo last undone change
- `g-` — Go to older text state in undo tree
- `g+` — Go to newer text state in undo tree
- `:earlier 5m` — Undo to state from 5 minutes ago
- `:later 5m` — Redo to state 5 minutes ahead
- `zf{motion}` — Create a fold over motion range
- `zo` — Open fold under cursor
- `zc` — Close fold under cursor
- `za` — Toggle fold under cursor
- `zR` — Open all folds in file
- `zM` — Close all folds in file
- `:set foldmethod=indent` — Fold based on indentation level
- `:set foldmethod=syntax` — Fold based on syntax highlighting

### 9.5 Command-Line Power
- `:!cmd` — Execute shell command
- `:r !cmd` — Insert output of shell command into buffer
- `:{range}!cmd` — Filter range through external command (e.g., `:%!jq .`)
- `:normal cmd` — Execute normal mode commands on addressed lines
- `:g/pattern/cmd` — Execute command on all lines matching pattern
- `:g!/pattern/cmd` — Execute command on all lines NOT matching pattern
- `:argdo cmd` — Execute command across all files in argument list
- `:bufdo cmd` — Execute command across all open buffers


## Module 10: Vim Plugins — Navigation and Editing

### 10.1 Telescope
- `:Telescope find_files` — Fuzzy find files in project
- `:Telescope live_grep` — Search file contents interactively
- `:Telescope buffers` — Fuzzy find open buffers
- `:Telescope help_tags` — Search vim help documentation
- Send to quickfix — From telescope results, send matches to quickfix list
- Custom pickers — Telescope is extensible with custom sources and actions

### 10.2 Flash / Leap — Precision Jumping
- `s{char}{char}` — Two-character search with labeled jump targets
- Treesitter selection — Incrementally select treesitter nodes
- Remote operations — Combine operator + flash to act on distant text (e.g., `yr` + flash to yank remote text)

### 10.3 nvim-surround
- `ys{motion}{char}` — Add surrounding (e.g., `ysiw"` wraps word in quotes)
- `ds{char}` — Delete surrounding (e.g., `ds"` removes surrounding quotes)
- `cs{old}{new}` — Change surrounding (e.g., `cs"'` changes double to single quotes)
- `S{char}` in visual mode — Surround visual selection

### 10.4 Comment.nvim
- `gcc` — Toggle line comment on current line
- `gc{motion}` — Toggle line comment over motion (e.g., `gcip` comments paragraph)
- `gbc` — Toggle block comment on current line

### 10.5 nvim-tree — File Explorer
- Toggle file tree — Open/close sidebar file explorer
- `hjkl` navigation — Navigate the tree with vim motions
- `a` — Create new file or directory
- `r` — Rename file or directory
- `d` — Delete file or directory
- Sync with buffer — Auto-reveal current file in tree


## Module 11: Vim Plugins — LSP, Completion, and Linting

### 11.1 LSP Fundamentals
- `gd` — Go to definition of symbol under cursor
- `gr` — Show all references to symbol under cursor
- `K` — Show hover documentation for symbol
- `<leader>rn` — Rename symbol across project
- `<leader>ca` — Show available code actions
- `[d` / `]d` — Jump to previous / next diagnostic
- `:Mason` — Manage LSP servers, formatters, and linters

### 11.2 nvim-cmp — Completion
- Trigger completion — Auto-trigger or manual trigger of completion menu
- `Ctrl+N` / `Ctrl+P` — Navigate completion items
- `Enter` / `Ctrl+Y` — Confirm selected completion
- Snippet expansion — Expand snippet and jump between placeholders
- Source priority — Configure LSP, buffer, path, snippet sources

### 11.3 Treesitter
- Incremental selection — `init_selection` then `node_incremental` to expand by syntax node
- `node_decremental` — Shrink selection by syntax node
- Treesitter text objects — Select functions, classes, parameters as text objects
- Treesitter folding — `:set foldmethod=expr` with treesitter fold expression

### 11.4 Linting and Formatting
- conform.nvim — Format code on save or on demand
- Range formatting — Format only visual selection
- nvim-lint — Asynchronous linting as you type
- Mason integration — Install and manage linters/formatters from within nvim


## Module 12: Git Integration in Vim

### 12.1 Fugitive
- `:Git` — Open fugitive status window (stage, unstage, commit)
- `:Git diff` — Show diff in vim
- `:Git log` — Browse commit history
- `:Gvdiffsplit` — Vertical split diff of current file vs index
- Stage hunks from `:Git` — Navigate to file, press `=` to expand, `s` to stage hunk
- `:Git blame` — Interactive blame with navigation to commits

### 12.2 Gitsigns
- `]c` / `[c` — Jump to next / previous git hunk
- Stage hunk — Stage the hunk under cursor
- Unstage hunk — Remove hunk from staging area
- Preview hunk — Show hunk diff inline
- Blame current line — Show git blame for line under cursor

### 12.3 Diffview
- `:DiffviewOpen` — Open full project diff view
- `:DiffviewFileHistory` — Browse file history with diffs
- Merge conflict workflow — View and resolve conflicts in diffview
- Navigate files — Cycle through changed files in diff panel

### 12.4 Vimdiff Merge Resolution
- 3-way diff layout — View LOCAL, BASE, REMOTE in split panes
- `:diffget` — Pull change from other buffer into current
- `:diffput` — Push change from current buffer to other
- `]c` / `[c` — Jump to next / previous diff hunk
- Choose ours/theirs/base — Select which version to keep for each conflict


## Module 13: Terminal File Managers

### 13.1 Yazi
- `h` / `l` — Navigate to parent / enter directory or open file
- `j` / `k` — Move selection up/down
- Preview pane — Automatic file preview with syntax highlighting
- `t` — New tab
- Bookmarks — Save and jump to bookmarked directories
- Bulk rename — Rename multiple files at once
- Shell cd-on-exit — Change shell directory to yazi's current directory on quit

### 13.2 Ranger / lf — Concepts
- Miller columns — Three-pane layout: parent | current | preview
- File preview — Text, image, PDF preview in terminal
- Bookmarks and marks — Quick jump to saved locations
- Custom commands — Extend with shell commands and scripts
- Rifle (ranger) — Smart file opener based on file type
- Comparison — yazi (Rust, fastest), ranger (Python, most features), lf (Go, lightweight)


## Module 14: Tmux Advanced and Plugins

### 14.1 Advanced Configuration
- Custom keybindings — Rebind prefix key and pane navigation (e.g., vim-style hjkl)
- Status bar customization — Configure left/right status, colors, segments
- vim-tmux-navigator — Seamless Ctrl+hjkl navigation between vim splits and tmux panes
- `prefix + :source ~/.tmux.conf` — Reload tmux configuration without restarting

### 14.2 Tmux Plugins
- tpm — Tmux Plugin Manager (install, update, remove plugins)
- tmux-resurrect — Save and restore tmux sessions across system restarts
- tmux-continuum — Automatic session saving at regular intervals
- tmux-yank — Copy to system clipboard from tmux copy mode
- tmux-fingers — Quick highlight and copy visible text patterns (URLs, paths, hashes)
- tmux-sessionist — Enhanced session management (create, switch, kill from keybinding)


## Module 15: Shell Scripting Essentials

### 15.1 Scripting Primitives
- `VAR="value"` — Variable assignment and `"$VAR"` quoting rules
- `if [[ condition ]]; then ... fi` — Conditionals with double brackets
- `for item in list; do ... done` — For loops
- `while condition; do ... done` — While loops
- `function_name() { ... }` — Function definitions
- `set -euo pipefail` — Strict mode (exit on error, unset vars, pipe failures)

### 15.2 Composition Patterns
- `cmd | xargs other_cmd` — Convert stdin to arguments
- `fd -e py | xargs rg pattern` — Find files then search contents
- `rg -l pattern | xargs sed -i 's/old/new/g'` — Find and replace across files
- `cat <<'EOF' ... EOF` — Here documents for multi-line strings
- `(cmd1; cmd2)` — Subshell grouping
- `trap 'cleanup_cmd' EXIT` — Run cleanup on script exit


## Module 16: Putting It All Together

### 16.1 Workflow Recipes
- Search project, edit matches — `rg pattern` → fzf select → vim quickfix → `:cdo s/old/new/g`
- Git conflict resolution — lazygit rebase → fugitive `:Git` → diffview merge → gitsigns stage
- Refactor symbol across files — LSP rename for simple cases, `:cdo` + macros for complex patterns
- Explore unfamiliar codebase — `fd` to find structure → `rg` to trace calls → `bat` to preview → fzf to narrow

### 16.2 Customization Patterns
- Shell alias chains — Compose fd + rg + fzf + bat into quick-access aliases
- fzf + rg + bat preview — `rg --files | fzf --preview 'bat --color=always {}'`
- Tmux + vim seamless navigation — vim-tmux-navigator for unified Ctrl+hjkl across panes and splits
- Personal tool shortcuts — Build muscle memory around your most-used tool combinations
