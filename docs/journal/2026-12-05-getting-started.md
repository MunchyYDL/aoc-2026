# 2026-12-05 — Getting started

Notes from a planning conversation with Claude (an AI assistant) before writing any
puzzle code. Claude did not help solve any puzzles: the Advent of Code FAQ asks
participants not to use AI for that. The conversation covered the purpose and setup of
this repository.

## Goal of this repository

Use Advent of Code 2026 as a hands-on Rust tutorial for people who don't write Rust
yet. AoC puzzles work well for this: each one is small and self-contained, yet they
naturally exercise ownership, iterators, pattern matching, `Option`/`Result` and the
standard collections.

## About Advent of Code 2026

- One puzzle per day, two parts each (part 2 unlocks after part 1), any language.
- Puzzles unlock at midnight US Eastern (06:00 in Stockholm).
- 2026 has **12 puzzles**, the same shorter format as 2025.
- There is **no global leaderboard**. Private leaderboards still exist.
- The FAQ asks people not to solve puzzles with AI. Here, AI is used only for tooling,
  docs and reviewing solutions *after* they're done.

## Current setup

- `.devcontainer/devcontainer.json`: based on the Microsoft devcontainers Rust
  image (`mcr.microsoft.com/devcontainers/rust:2-1-trixie`), otherwise the
  template defaults. See *Base image* below.
- `.github/dependabot.yml`: weekly updates for the devcontainer image.

## Ideas discussed for a tutorial-friendly setup

- **Editor tooling in the devcontainer.** Add `rust-lang.rust-analyzer` (and
  optionally `vadimcn.vscode-lldb` for debugging) under
  `customizations.vscode.extensions`, so readers get inline types and errors right
  away. Confirm `rustfmt` and `clippy` are present, since Clippy's suggestions are
  good teaching material.
- **Keep puzzle inputs out of git.** AoC asks people not to redistribute inputs or
  puzzle text. Ignore something like `inputs/` and let each reader fetch their own.
  For tests, prefer small examples written by hand.
- **Project layout.** The simplest option is one crate with a binary per day
  (`src/bin/day01.rs`, run with `cargo run --bin day01`). A workspace with a crate
  per day is more "real-world" but heavier for beginners.
- **Tests as structure.** Each day gets a `#[test]` for the example, which
  introduces `cargo test` early and gives every solution the same shape:
  parse → part 1 → part 2.
- **Few dependencies early on.** Stick to `std` for the first days. Crates such as
  `itertools` or `anyhow` can come later, each as a small lesson of its own.

## Base image: `rust:2-1-trixie`

The dev container uses `mcr.microsoft.com/devcontainers/rust:2-1-trixie`. The tag
has three parts:

| Part     | Meaning |
|----------|---------|
| `2`      | Major version of the *dev container image* itself. Pinning it avoids surprise breaking changes to the image. |
| `1`      | Rust version: the latest stable Rust 1.x. |
| `trixie` | The Debian release the image is built on. |

The image also comes with rust-analyzer, CodeLLDB and Even Better TOML configured
for VS Code, so no extra `customizations` were needed.

### Trixie vs bookworm

Both are Debian releases, and the image is published for both, on x86-64 and
arm64 (so it also runs natively on Apple Silicon):

- **trixie = Debian 13.** The current *stable* release, out since August 2025,
  with full support until August 2028 and LTS until mid-2030. It's the default
  in the current devcontainers Rust template.
- **bookworm = Debian 12.** Now *oldstable*, receiving only Long Term Support
  (until mid-2028).

For this project the choice matters little: the Rust toolchain is installed with
rustup, independent of Debian's own packages. The Debian version mostly affects
system packages you `apt install` and the system libraries that crates may link
against. Trixie was chosen because it's the current stable release with the
longest remaining support. Bookworm is mainly worth it if you need to match an
older production environment.

**More information:**

- Image docs, tags and variants:
  <https://github.com/devcontainers/images/tree/main/src/rust>
- Debian release overview and support timeline: <https://www.debian.org/releases/>
- What's new in trixie compared to bookworm (release notes):
  <https://www.debian.org/releases/trixie/release-notes/whats-new.html>
- Bookworm's status as oldstable: <https://www.debian.org/releases/bookworm/>

### Added: cargo-nextest

`postCreateCommand` installs [cargo-nextest](https://nexte.st/), a faster test
runner, using the official install script:

```jsonc
"postCreateCommand": "curl -LsSf https://get.nexte.st/install.sh | sh"
```

Earlier options considered:

- **`cargo install cargo-nextest --locked`** compiles from source, which takes
  minutes on every container rebuild.
- **A hand-written script that downloads the right tarball per architecture.**
  The official script already detects the OS and CPU (x86_64 or aarch64),
  verifies the SHA-256 checksum, falls back to a static musl build when glibc is
  too old, and installs into `$CARGO_HOME/bin`, which the image sets so the
  binary ends up on `PATH`.

Run tests with `cargo nextest run`. Note that nextest doesn't run doctests, so use
`cargo test --doc` for any doc examples in `lib.rs`.

## Decisions

### Project layout: one package, one binary per day

```
aoc-2026/
├── Cargo.toml
├── src/
│   ├── lib.rs          # shared helpers (e.g. reading inputs)
│   └── bin/
│       ├── day01.rs
│       ├── day02.rs
│       └── ...
└── inputs/             # git-ignored
```

A Cargo workspace was considered and rejected for now. The reasons:

- **Simplicity.** One `Cargo.toml`, one `target/`, one dependency list. Cargo finds
  every file in `src/bin/` automatically, so adding a day means adding a file.
- **It's a real convention.** `src/bin/` is how ordinary Rust projects ship several
  executables.
- **Shared code through `lib.rs`.** Each day can `use aoc_2026::...`, which also
  makes a natural first lesson on modules and `pub`.
- **Right size.** Twelve small, mostly-`std` puzzles don't need what a workspace
  offers (separate dependency sets, independent versioning).

Revisit if a single day needs a heavy dependency the others don't, or if days should
become standalone projects readers can copy out. Converting later is mechanical and
could become a tutorial chapter of its own.

## Next steps

- [x] Decide on the project layout (see Decisions)
- [x] Update `devcontainer.json` with extensions and tooling (extensions come with the image; nextest via `postCreateCommand`)
- [x] Add `.gitignore` (including `inputs/` and `target/`)
- [x] Write a README aimed at readers who are new to Rust (root `README.md`, drafted by Claude)
