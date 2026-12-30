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

You can also install Rust locally instead: see
[Installing Rust locally](#installing-rust-locally).

## New to Rust?

You don't need to know Rust before starting here, but it helps to have a few
resources at hand. All of these are free and maintained by the Rust project:

- **[rust-lang.org](https://www.rust-lang.org/)** is the official site. Its
  [Learn](https://www.rust-lang.org/learn) page collects the resources below.
- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, usually
  just called *"the book"*, teaches the language from the ground up, with small
  projects along the way. Chapters 1–8 cover most of what the first few days need;
  chapters 4 (ownership) and 8 (collections) are worth reading early.
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)** covers the same
  ground with more code and less prose, if you prefer learning that way.
- **[The standard library docs](https://doc.rust-lang.org/std/)** are where you'll
  look things up while solving puzzles (try searching for `str::lines` or
  `Iterator::sum`).

With Rust installed you also have offline copies: `rustup doc --book` and
`rustup doc --std`.

### Installing Rust locally

If you're not using the dev container, install Rust with
[rustup](https://rustup.rs/), the official installer. On macOS and Linux:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs/).
Then check that it works:

```sh
rustc --version
cargo --version
```

rustup installs `rustc` (the compiler), `cargo` (the build tool and package
manager), `rustfmt` and `clippy`. Run `rustup update` now and then to get the
latest stable release. On Linux you also need a C linker such as `gcc`, and on
macOS the Xcode command line tools (`xcode-select --install`).

For editing, [VS Code](https://code.visualstudio.com/) with the
[rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
extension is a good default. Any editor that supports rust-analyzer works.

### Exploring on your own: Rustlings

[Rustlings](https://rustlings.rust-lang.org/)
([GitHub](https://github.com/rust-lang/rustlings)) is a set of small exercises
that get you reading and writing Rust in your own editor. Each exercise is a file
that doesn't compile or whose tests fail, and your job is to fix it. It follows
the book's chapters, so it pairs well with reading the book alongside.

```sh
cargo install rustlings   # install the rustlings command
rustlings init            # creates a rustlings/ folder in the current directory
cd rustlings
rustlings                 # start; it watches your files as you edit them
```

Run `rustlings init` **outside** this repository (for example in your home
folder), so the exercises become their own project instead of a folder inside
this one. If you use the dev container, note that anything installed with
`cargo install` disappears when the container is rebuilt, so Rustlings is
usually easier to run with a local Rust install.

## Project layout

```
aoc-2026/
├── Cargo.toml
├── .cargo/
│   └── config.toml     # command aliases (cargo rd / cargo td)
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

3. Run the tests (small examples written by hand for each day):

   ```sh
   cargo test --bin day01   # one day
   cargo test               # everything
   ```

### Shorter commands

The repo defines a few [Cargo aliases](https://doc.rust-lang.org/cargo/reference/config.html#alias)
in `.cargo/config.toml`, so you don't have to type the full commands. They work
anywhere Cargo does, with nothing extra to install:

| Alias | Same as | Example |
|-------|---------|---------|
| `cargo run-day`, `cargo rd` | `cargo run --quiet --bin` | `cargo rd day02` |
| `cargo test-day`, `cargo td` | `cargo test --bin` | `cargo td day02` |
| `cargo nextest-day`, `cargo ntd` | `cargo nextest run --bin` | `cargo ntd day02` |

Anything after the day's name is passed on as usual:

```sh
cargo rd day02 --release            # optimized build
cargo td day02 optimal              # only tests whose names contain "optimal"
cargo td day02 -- --nocapture       # also show println! output from tests
```

`--quiet` hides Cargo's own *Compiling…/Running…* lines, so you only see the
day's output. Compiler errors and warnings are still shown.

The `ntd` aliases use [cargo-nextest](https://nexte.st/), a test runner with
tidier output (one line per test, with timings, and a summary). The dev
container installs it. With a local Rust install, install it first (see
[nexte.st](https://nexte.st/)), or `cargo ntd` fails with
`no such command: nextest`. Nextest doesn't run doc tests, and to see `println!`
output it takes `--no-capture` (no `--` needed): `cargo ntd day02 --no-capture`.

### Puzzle text stays on the AoC site

Each day's file links to its puzzle instead of copying it, with an inner doc
comment (`//!`) at the very top. It documents the file itself:

```rust
//! Day 01: <puzzle title>
//! <https://adventofcode.com/2026/day/1>
```

The day numbers in the table below link to the puzzles as well. Notes in this repo
describe the *approach* and the Rust it uses, not the puzzle itself.

## Code style

Run `cargo fmt` to format the code with
[rustfmt](https://github.com/rust-lang/rustfmt), and `cargo clippy` for lint
suggestions. In the dev container, Rust files are also formatted automatically
when you save them. rustfmt keeps code within 100 columns, but on stable Rust it
**doesn't wrap comments**, so comments follow a few conventions:

- **Wrap comments at 80 columns.** The dev container shows rulers at 80 and 100,
  and includes the [Rewrap Revived](https://marketplace.visualstudio.com/items?itemName=dnut.rewrap-revived)
  extension: put the cursor in a comment and press `Alt+Q` to re-flow it to 80
  columns (press it again to cycle to 100).
- **The first line of a `///` doc comment is one short sentence** that makes sense
  on its own, since rust-analyzer and `cargo doc` show it in hovers and lists. Put
  details after a blank `///` line.
- **Keep commented-out code apart from prose.** Rewrap treats adjacent comment
  lines as one paragraph, so separate them with an empty `//` line, or it will
  merge the code into the sentence above.
- **Keep longer explanations out of the code.** Use the `//!` comment at the top
  of the file, or the [journal](docs/journal/).

```rust
/// Parses the puzzle input into one number per line.
///
/// Lines are trimmed and blank lines are skipped. Panics with the line
/// number if a line isn't a valid number.
fn parse_input(input: &str) -> Vec<i32> {
```

> rustfmt has options for wrapping comments (`wrap_comments` and
> `comment_width`), but they're still unstable and only work with a nightly
> toolchain. Once they're stabilized, a `rustfmt.toml` with `wrap_comments = true`
> can replace the manual `Alt+Q`.

## Progress

| Day | Part 1 | Part 2 | Rust topics |
|-----|:------:|:------:|-------------|
| [01](https://adventofcode.com/2026/day/1) |   ⭐   |   ⭐   | iterators (`lines`, `map`, `collect`, `product`), `HashMap` entry API, `sort_by_key` with `Reverse`, sorting in both directions, unit tests |
| [02](https://adventofcode.com/2026/day/2) |   ⭐   |   ⭐   | `chars`, `cycle`, `take`, `rev`, collecting into a `String`, let chains, `cfg!(test)`, `Result` with `?` in `main`, `HashMap` entry API, table-driven tests |
| [03](https://adventofcode.com/2026/day/3) |   ⭐   |        | structs and methods, `FromStr` and `parse`, `Display`, `chunk_by`, `flat_map`, `all`, generic functions, tuple destructuring |
## Development journal

[`docs/journal/`](docs/journal/) records the project's decisions and changes as dated
entries, so you can see how it was built as well as what it contains.

## About AI use

The Advent of Code FAQ asks participants not to use AI to solve the puzzles. **All
puzzle solutions here are written by hand.** An AI assistant (Claude) was used for
project setup discussions, documentation, and reviewing solutions *after* they were
completed. Where that's the case, the journal says so.
