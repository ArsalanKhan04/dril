# Module 2: Vim Core Motions

Vim's power comes from composability: a small set of motions
combines with operators to produce hundreds of editing commands.
But it all starts with knowing how to move. This module builds
your fluency with the motions that everything else depends on.


## The Philosophy

In most editors, you reach for the mouse or hold an arrow key to
get where you want. In Vim, you describe where you want to go:

  - "go to the next word" — press `w`
  - "find the opening parenthesis" — press `f(`
  - "jump to the last line" — press `G`

You think in terms of destination, not individual steps. Once
motions are in your fingers, you will combine them with operators
like `d` (delete), `c` (change), and `y` (yank) to edit at the
same speed you navigate. Those operators come in a later module —
for now, focus entirely on moving.


## The Home Row: h j k l

Vim uses `h`, `j`, `k`, `l` instead of arrow keys because your
fingers never leave the home row. This feels strange at first but
becomes natural quickly.

  - `h` — Move left one character.
  - `j` — Move down one line. Think of j as having a downward
    hook — it points down.
  - `k` — Move up one line. Think of k as pointing up.
  - `l` — Move right one character.

You will rarely use h and l for long distances. The word and
character search motions below are almost always faster. But j
and k are your primary way to move between lines.


## Word Motions

Vim has a specific definition of a "word": a sequence of letters,
digits, and underscores, OR a sequence of punctuation characters.
Spaces separate words. A "WORD" (capital) is simpler: anything
separated by whitespace.

For example, in `foo_bar.baz`, Vim sees three words (`foo_bar`,
`.`, `baz`) but only one WORD (`foo_bar.baz`).

  - `w` — Move forward to the start of the next word.
    The most common motion. Press it repeatedly to hop through
    code word by word.

  - `b` — Move backward to the start of the previous word.
    Think "B" for Back. The reverse of `w`.

  - `e` — Move forward to the end of the current or next word.
    Less common than `w`, but useful when you need to land on
    the last character of a word.

  - `W`, `B`, `E` — The WORD variants. These skip over
    punctuation and only stop at whitespace boundaries. Use them
    when you want to jump over complex expressions like
    `obj.method(arg)` in one move.


## Character Search

These are the fastest way to move to a specific spot on the
current line. Master these and you will rarely need to press
`l` more than once.

  - `f{char}` — Find forward. Jump to the next occurrence of
    {char} on the current line. The cursor lands ON the character.
    Example: `f(` jumps to the next opening parenthesis.

  - `F{char}` — Find backward. Same as `f` but searches left.

  - `t{char}` — Till forward. Jump to just BEFORE the next
    occurrence of {char}. The cursor stops one character before
    the target. This is especially useful when combined with
    operators — `dt)` deletes everything up to but not including
    the closing parenthesis.

  - `T{char}` — Till backward. Same as `t` but searches left.

  - `;` — Repeat the last f/F/t/T search in the same direction.
    If you used `f,` to find a comma and there are more commas
    ahead, press `;` to jump to the next one without retyping
    the search.

  - `,` — Repeat the last f/F/t/T search in the opposite
    direction. Use it to go back if you overshot.

A common pattern: `f,;;` finds the first comma, then jumps to
the third one. This is often faster than counting.


## Line Motions

Three shortcuts get you to specific positions on the current line:

  - `0` — Move to column zero, the very first position on the
    line. This is the absolute start, including any leading
    whitespace.

  - `^` — Move to the first non-blank character. In code with
    indentation, `^` skips the spaces and lands on the first
    real character. This is usually what you want.

  - `$` — Move to the last character of the line. Think of it
    like the end anchor in regular expressions.

The difference between `0` and `^` matters in code: `0` goes to
column 0 (the margin), while `^` goes to the start of the content
(after indentation).


## File Motions

These move you through the entire file:

  - `gg` — Go to the first line of the file. Two quick taps of
    `g` and you are at the top.

  - `G` — Go to the last line of the file. Capital G jumps to
    the bottom. You can also use `{number}G` to go to a specific
    line number.

  - `}` — Jump forward to the next blank line (paragraph
    boundary). In code, this often means the next empty line
    between blocks of code.

  - `{` — Jump backward to the previous blank line.

  - `%` — Jump to the matching bracket, parenthesis, or brace.
    Put your cursor on a `(` and press `%` to jump to the
    matching `)`. Works with `()`, `[]`, and `{}`. Essential
    for navigating nested code.


## Counts

Most motions accept a count prefix. Type a number before a
motion to repeat it that many times:

  - `3w` — Move forward three words
  - `5j` — Move down five lines
  - `2f,` — Jump to the second comma ahead

The drills will show you the optimal keystroke count for each
exercise. Using counts is often the key to matching it. For
example, `2w` is two keystrokes to move two words, while pressing
`w` twice is also two keystrokes — but `2w` scales to `10w`.


## What the Drills Will Test

The drills in this module are motion drills. Each one shows you
a simulated text buffer with your cursor highlighted in white and
a target position highlighted in yellow. Use the motions you just
learned to move the cursor to the target.

Your keystroke count is tracked and compared to the optimal
solution. Three stars means you matched or nearly matched the
optimal count. If you get stuck, press `?` for hints.

Try different approaches — there are often multiple ways to reach
the target. The drills reward efficiency, not a single "right"
answer.


Press Enter to start drilling.
