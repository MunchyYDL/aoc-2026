# Advent of Code 2026 in Rust

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written as a
hands-on **introduction to Rust for people who don't use it yet**.

AoC puzzles are small and self-contained, which makes them a good way to meet Rust's
core ideas on real problems: ownership and borrowing, iterators, pattern matching,
`Option`/`Result` and the standard collections. You won't need to learn a large
codebase first.

> **Note:** This repo contains no puzzle text and no puzzle inputs. Advent of Code asks
> people not to redistribute them. Read the puzzles on the AoC site and use your own
> input.

## Getting started

The easiest way to get a working Rust toolchain is the included **dev container**.

1. Install [Docker](https://www.docker.com/) (or a compatible runtime) and
   [VS Code](https://code.visualstudio.com/) with the
   [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers)
   extension.
2. Clone this repository and open it in VS Code.
3. Choose **"Reopen in Container"** when prompted.

You can also install Rust locally with [rustup](https://rustup.rs/).

## Project layout

```
aoc-2026/
├── Cargo.toml
├── src/
│   ├── lib.rs          # shared helpers (e.g. reading inputs)
│   └── bin/
│       ├── day01.rs    # one binary per day
│       └── ...
├── inputs/             # your puzzle inputs (git-ignored)
└── docs/
    └── journal/        # notes on how this project was built
```

Each day is a separate binary in `src/bin/`, and code shared between days lives in
`src/lib.rs`. The [journal](docs/journal/) explains why this layout was chosen.

## Running a day

1. Save your puzzle input from the AoC site as `inputs/dayXX.txt` (for example
   `inputs/day01.txt`).
2. Run the day:

   ```sh
   cargo run --bin day01
   ```

   Add `--release` for days where performance matters.

3. Run the tests (built from the puzzle's examples):

   ```sh
   cargo test --bin day01   # one day
   cargo test               # everything
   ```

## Progress

| Day | Part 1 | Part 2 | Rust topics |
|-----|:------:|:------:|-------------|
| 01  |        |        |             |

## Development journal

[`docs/journal/`](docs/journal/) records the project's decisions and changes as dated
entries, so you can see how it was built as well as what it contains.

## About AI use

The Advent of Code FAQ asks participants not to use AI to solve the puzzles. **All
puzzle solutions here are written by hand.** An AI assistant (Claude) was used for
project setup discussions, documentation, and reviewing solutions *after* they were
completed. Where that's the case, the journal says so.
