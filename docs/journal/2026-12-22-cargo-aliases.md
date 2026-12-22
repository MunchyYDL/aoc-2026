# 2026-12-22 — Cargo aliases for running a day

Typing `cargo run --bin day02` and `cargo test --bin day02` all the time got
tedious, so the repo now has Cargo aliases in `.cargo/config.toml`:

```toml
[alias]
run-day = "run --quiet --bin"
rd = "run-day"
test-day = "test --bin"
td = "test-day"
```

So `cargo rd day02` runs day 2, and `cargo td day02` runs its tests. The README's
*Running a day* section has a new *Shorter commands* part with a table and
examples, and the project layout shows the new file.

Two more aliases were then added by hand, for
[cargo-nextest](https://nexte.st/), because its output is nicer (one line per
test with timings, and a summary at the end):

```toml
nextest-day = "nextest run --bin"
ntd = "nextest-day"
```

`cargo ntd day02 optimal` works the same way as `td`, with the test filter after
the day's name. Nextest is installed by the dev container's
`postCreateCommand`, so with a local Rust install `cargo ntd` only works after
installing nextest; the README says so and links to the installation page. Two
differences from `cargo test` worth knowing: nextest doesn't run doc tests, and
it shows `println!` output with `--no-capture` instead of `-- --nocapture`.

## How Cargo aliases work

- **Plain text substitution.** Whatever you type after the alias is added to the
  end: `cargo rd day02 --release` becomes `cargo run --quiet --bin day02
  --release`. That's why one alias works for every day.
- **Order matters.** `--bin` must come last in the alias, so the day's name
  lands right after it. `run --bin --quiet` fails with
  `error: "--bin" takes one argument.`
- **Aliases can point to other aliases.** `rd = "run-day"` means the options are
  written once. Cargo expands aliases until it reaches a real command, and a
  loop (`a = "b"`, `b = "a"`) stops with an "unresolvable recursive definition"
  error instead of hanging.
- **List form.** `run-day = ["run", "--quiet", "--bin"]` means the same thing,
  and is useful if an argument ever contains a space.
- **`--quiet` only for running.** It hides Cargo's *Compiling…* lines but still
  shows errors and warnings. For `cargo test` it would also shorten the output
  to one dot per test, so `test-day` doesn't use it.
- **Built in:** Cargo already has `cargo r` (run) and `cargo t` (test).

All of these behaviours were tried on a copy of the project before adding the
file.

## Not done (yet): accepting `day02`, `02` or `2`

Aliases can't contain logic, so accepting different ways of writing the day
needs code. Options discussed:

- **A shell script** (`./day 2`): a few lines of bash, nothing to install, but
  it doesn't work in a plain Windows terminal.
- **[`just`](https://github.com/casey/just)** (`just run 2`): readable recipes,
  but one more tool to install, both locally and in the dev container.
- **The xtask pattern** (`cargo xtask run 2`): a small Rust program in the repo
  plus one alias, `xtask = "run --package xtask --"`. It works wherever Cargo
  does, but turns the project into a Cargo workspace. It would be a good Rust
  exercise of its own (argument parsing, `std::process::Command`).

Decision: plain aliases for now. The xtask may come later as a separate step.
