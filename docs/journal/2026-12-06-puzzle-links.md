# 2026-12-06 — Linking to puzzles instead of copying them

Discussed with Claude whether to include each day's puzzle text in the repo, so
it's self-contained apart from your own input, or to link to it instead.

## Decision: link, don't copy

The [Advent of Code FAQ](https://adventofcode.com/2026/about) asks people not to
put puzzle text or personal inputs in code repositories ("free to *use*, not free
to copy"), and the README already promises the repo contains neither. Copying the
text wouldn't make the repo truly self-contained anyway: readers still need an AoC
account for their input and have to solve part 1 on the site to unlock part 2.

Linking keeps the repo connected to the puzzles while the commits stay small and
contain only our own work.

## Conventions

- **Doc comment at the top of each day's file**, with the puzzle title and link:

  ```rust
  //! Day 1: <puzzle title>
  //! <https://adventofcode.com/2026/day/1>
  ```

  `//!` is an *inner* doc comment: it documents the item it's inside (here the
  file/crate itself), whereas `///` documents the item that follows it.
- **Day numbers in the README's Progress table link to the puzzles.**
- **Notes describe our own approach** and the Rust concepts used, never a
  restatement of the puzzle.
- **Test examples are written by hand** where possible rather than copied from
  the puzzle text.

The README's *Running a day* section now describes these conventions.
