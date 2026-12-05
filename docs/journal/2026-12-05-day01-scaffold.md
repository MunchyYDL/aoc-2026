# 2026-12-05 — Day 1 scaffold check

Asked Claude to look at Day 1. `src/bin/day01.rs` is still the `cargo new` stub
(prints "Hello, world!", with a placeholder test), so there was no solution to
review yet. Claude only commented on the scaffolding; it did not discuss the
puzzle.

## Notes on the current scaffold

- **The placeholder test passes.** It started out as `assert_eq!(true, false)`,
  which failed on purpose as a reminder, but was changed to
  `assert_eq!(true, true)` so anyone cloning the repo can run `cargo test` and see
  it go green. It doesn't test anything yet; it'll be replaced with the puzzle's
  example once part 1 is written.
- **`use super::*;` is unused** in the test module, so the compiler warns about
  it. It becomes useful once the tests call functions from the parent module.
- **A temporary `src/main.rs`** was used to try out `cargo run` and `cargo test`
  before adding the first day, and has been removed again. `src/bin/day01.rs` is
  now the only target, which matches the agreed layout. `src/lib.rs` will be added
  once there's shared code worth putting in it.
- **Commit:** `Cargo.toml`, `Cargo.lock`, `src/` and the `.gitignore` change are
  committed together as the Day 1 starting point, before any puzzle code.
  `Cargo.lock` belongs in git for a project that builds binaries, so builds are
  reproducible.

## Running one day's tests

- `cargo test --bin day01` builds and runs only the tests inside `src/bin/day01.rs`.
- `cargo test --bin day01 part1` runs only the tests whose names contain `part1`.
- `cargo test --bin day01 -- --nocapture` also shows `println!` output from tests.
- With nextest: `cargo nextest run --bin day01`.
- Plain `cargo test` runs the tests of every target, so one failing day makes
  the whole run fail.

## The `target/` directory

`target/` is where Cargo puts everything it builds. It's generated, so it's
git-ignored (`/target` in `.gitignore`, a line `cargo new` adds) and safe to delete
at any time. The next build recreates it. What's inside right now:

```
target/
├── CACHEDIR.TAG           # tells backup tools this is a cache they can skip
├── .rustc_info.json       # cached `rustc -vV` output
├── flycheck0/             # rust-analyzer's background `cargo check` output
└── debug/                 # output of the default (dev) profile
    ├── day01              # the binary that `cargo run --bin day01` runs
    ├── day01.d            # which source files that binary was built from
    ├── examples/          # binaries from an `examples/` folder (empty here)
    ├── incremental/       # incremental compilation cache: faster rebuilds
    └── build/
        └── aoc-2026/      # one folder per package
            └── <hash>/    # one folder per "build unit"
                ├── fingerprint/  # what Cargo uses to decide if a rebuild is needed
                └── out/          # that unit's compiled output
```

### Two kinds of output

Recent Cargo separates **final artifacts** (what you asked for, such as the
`day01` binary) from **intermediate artifacts** (everything needed to produce
them). The intermediates live under `build/`, grouped by package and then by a
hash that identifies one *build unit*: one target compiled one particular way.

That's why there are many hash folders for just one binary. `day01` is built
differently for `cargo run`, for `cargo test`, and for rust-analyzer's
`cargo check`, and each of those is its own unit:

- the normal `day01` binary,
- the **test binary**, named `day01-<hash>` (it's bigger, since it includes the
  test harness and your `#[test]` functions). This is what
  `cargo test --bin day01` actually runs,
- `.rmeta` files from `cargo check`, which only type-check and produce no binary.

The final binary is then copied (in practice, hard-linked) up to
`target/debug/day01`, so it has a short, stable path.

Older Cargo versions and many tutorials show a flat `target/debug/deps/` folder
holding all of this instead. Cargo treats the layout of `build/` as an internal
detail, so don't write scripts that depend on paths inside it. Only the final
artifacts in `target/debug/` and `target/release/` are a stable interface.

### Other things worth knowing

- **`debug/` vs `release/`.** A plain `cargo build`/`run`/`test` uses the dev
  profile and writes to `target/debug/`: fast to compile, keeps debug info, checks
  for integer overflow, but the code runs slowly. `--release` uses the release
  profile and writes to `target/release/`: slower to compile, much faster to run.
  Debug is fine most AoC days; `--release` helps when a solution does a lot of
  brute-force work.
- **Old files aren't removed.** Cargo adds and updates but doesn't tidy up, so
  `target/debug/aoc-2026` and its build units are still there from the temporary
  `main.rs`. That's harmless. `cargo clean` deletes the whole `target/` directory
  if you want a clean slate or the disk space back (it's ~25 MB now, and grows
  quickly once dependencies are added).
- **`target/` vs `/target` in `.gitignore`.** A leading slash anchors the pattern
  to the repository root, so `/target` only ignores the top-level folder, while
  `target/` would ignore a folder named `target` anywhere in the repo. Both work
  here; `/inputs` uses the same anchored style.
- **Moving it.** The `CARGO_TARGET_DIR` environment variable (or `build.target-dir`
  in `.cargo/config.toml`) puts final artifacts elsewhere, and `build.build-dir`
  does the same for the intermediates. Handy for sharing a build cache between
  projects, but not needed here.

More: [Cargo book: build cache](https://doc.rust-lang.org/cargo/reference/build-cache.html).

## README: "New to Rust?"

Claude added a *New to Rust?* section to the README with links to rust-lang.org,
the book, Rust by Example and the standard library docs, instructions for
installing Rust locally with rustup, and how to get started with Rustlings for
practising on your own. Rustlings' commands come from its
[website](https://rustlings.rust-lang.org/) as of today. The README suggests
running `rustlings init` outside this repo, so the exercises don't end up nested
inside it.

## Next

Write day 1 by hand, then ask for a review.
