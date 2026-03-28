# Module 1: Shell Foundations

Every time you type a command in your terminal, you are using a line
editor called Readline. Most people type commands character by
character and use the arrow keys to fix mistakes. But Readline has
a full set of keyboard shortcuts that let you jump, delete, and
rearrange text instantly.

These shortcuts work everywhere Readline is active: bash, zsh, the
Python REPL, irb, psql, and many other interactive programs. Learn
them once and they pay off across every tool you use.


## Cursor Movement

The most basic shortcuts move your cursor without touching the
arrow keys.

There is a simple pattern to remember: Ctrl moves by character or
line, while Alt moves by word.

  - `Ctrl+A` — Jump to the beginning of the line.
    Think "A" for the start of the alphabet. This is faster than
    holding the left arrow key. Use it whenever you need to go
    back and fix the start of a command.

  - `Ctrl+E` — Jump to the end of the line.
    Think "E" for End. The counterpart to Ctrl+A. Use it to get
    back to the end after editing the middle of a command.

  - `Alt+B` — Move backward one word.
    Think "B" for Back. Jumps over a whole word at a time instead
    of crawling character by character.

  - `Alt+F` — Move forward one word.
    Think "F" for Forward. The counterpart to Alt+B. Together
    they let you hop through a command word by word.

Notice the pattern: Ctrl+A and Ctrl+E operate on the whole line,
while Alt+B and Alt+F operate on words. This Ctrl=line vs Alt=word
pattern shows up throughout Readline.


## The Kill Ring

Readline has its own clipboard called the "kill ring." When you
delete text with any of the shortcuts below, the deleted text is
saved. You can then paste it back with Ctrl+Y. This is more
powerful than just deleting — it lets you cut and rearrange parts
of your command.

  - `Ctrl+W` — Delete the word behind the cursor.
    Think "W" for Word. Removes the word to the left. The deleted
    text goes into the kill ring.

  - `Ctrl+U` — Delete from the cursor to the beginning of the line.
    Wipes everything to the left. Useful when you want to start
    over without pressing Ctrl+C.

  - `Ctrl+K` — Delete from the cursor to the end of the line.
    Think "K" for Kill. Wipes everything to the right. Paired with
    Ctrl+A or Ctrl+E, you can delete any portion of a command.

  - `Ctrl+Y` — Paste (yank) the last killed text.
    Think "Y" for Yank. Whatever Ctrl+W, Ctrl+U, or Ctrl+K
    deleted, Ctrl+Y puts it back at the cursor position. This is
    how you move text around on the command line.

  - `Alt+D` — Delete the word ahead of the cursor.
    The forward counterpart to Ctrl+W. Deletes the word to the
    right. The deleted text goes into the kill ring.

A typical workflow: you realize the middle of your command is wrong.
Use Alt+B to jump back to it, Ctrl+W to kill the wrong word, type
the correct word, then continue. Or use Ctrl+U to kill the whole
left side, retype it, then Ctrl+Y to paste back the right side.


## Utility Shortcuts

These do not move the cursor or edit text, but they save you time
every day.

  - `Ctrl+L` — Clear the terminal screen.
    Much faster than typing "clear" and pressing Enter. Your
    current command line is preserved at the top of a fresh screen.

  - `Ctrl+R` — Reverse search through command history.
    Think "R" for Reverse. Press Ctrl+R and start typing — Readline
    searches backward through your history for a matching command.
    Press Ctrl+R again to cycle through matches. Press Enter to
    run the match, or Esc to cancel. This is one of the most
    time-saving shortcuts you will learn.

  - `Ctrl+Z` — Suspend the current foreground process.
    The process pauses and you get your shell prompt back. Type
    "fg" to bring it back to the foreground, or "bg" to let it
    continue running in the background. Useful when you are in
    a program like vim or less and need to quickly run a shell
    command.


## What the Drills Will Test

The drills in this module are all keystroke drills. Each one shows
you a description of what to do and waits for you to press the
correct key combination. If you get stuck, press `?` to reveal
hints — up to three hints per drill, with the last hint giving
the answer directly.

Try to recall the shortcut from memory before using hints. The
goal is to build the muscle memory so these shortcuts become
automatic.


Press Enter to start drilling.
