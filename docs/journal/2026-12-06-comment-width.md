# 2026-12-06 — Keeping comments readable

Several comments in `day01.rs` had grown to 110–180 characters. Discussed with
Claude whether a project-wide setting could keep them shorter.

## What rustfmt can do today

| Option          | What it does              | Default | Stable?                  |
|-----------------|---------------------------|---------|--------------------------|
| `max_width`     | Max line width for code   | 100     | Yes, but doesn't touch comments |
| `wrap_comments` | Wrap comments             | `false` | No ([rustfmt#3347](https://github.com/rust-lang/rustfmt/issues/3347)) |
| `comment_width` | Width to wrap comments at | 80      | No ([rustfmt#3349](https://github.com/rust-lang/rustfmt/issues/3349)) |

(From rustfmt's [Configurations.md](https://github.com/rust-lang/rustfmt/blob/master/Configurations.md).)

The comment options only work with `cargo +nightly fmt`; stable rustfmt warns
about them and ignores them. Adding a nightly toolchain to the dev container
just for this felt like too much for a beginner tutorial. The options are
tracked for stabilization, but there's no date for it, so this can be revisited
when they reach stable: a `rustfmt.toml` with `wrap_comments = true` and
`comment_width = 80` would then do it automatically.

## Decision: editor support plus a convention

- **`.devcontainer/devcontainer.json`** now has `customizations.vscode`:
  - the [Rewrap Revived](https://marketplace.visualstudio.com/items?itemName=dnut.rewrap-revived)
    extension (`dnut.rewrap-revived`), a maintained fork of the original
    [Rewrap](https://stkb.github.io/Rewrap/) (`stkb.rewrap`), which is no longer
    maintained. It's also on Open VSX. `Alt+Q` re-flows the comment under the
    cursor. It understands `//`, `///` and `//!`.
  - `editor.rulers: [80, 100]` for Rust files. Rewrap wraps to the first ruler
    when `rewrap.wrappingColumn` isn't set, and pressing `Alt+Q` again cycles to
    the next one, so the order matters: 80 for comments first, then 100 for
    rustfmt's code width.

  These are merged with what the base image already configures (rust-analyzer,
  CodeLLDB, Even Better TOML). Rebuild the container to pick them up.
- **README "Code style" section** with the convention: wrap comments at 80, a
  short one-sentence summary as the first line of `///` comments, details after
  a blank `///` line, and longer explanations in `//!` or the journal.

## First pass with Rewrap

The comments in `day01.rs` were re-flowed to 80 columns. Things learned:

- **Rewrap joins adjacent comment lines into one paragraph,** including
  commented-out code. The commented-out `include_str!` line directly under the
  explanation got merged into it and split again, leaving
  `// const INPUT: &str = // include_str!(...)`. Separate commented-out code from
  prose with an empty `//` line (or select only the prose before `Alt+Q`).
- **It can split inline code.** `cargo nextest run --bin day01` ended up broken
  across two lines. Worth a quick look after wrapping; rephrasing the sentence
  usually fixes it.
- **Doc comment summaries read best as full sentences** ending with a period,
  describing what the item does ("Reads the input and prints the answer to each
  part."), since that line is what hovers and `cargo doc` show.

## Later additions to the dev container settings (2026-12-13)

Two more settings for Rust files under `customizations.vscode.settings["[rust]"]`:

- `"editor.formatOnSave": true` runs rustfmt (through rust-analyzer) every time a
  file is saved, so `cargo fmt` rarely finds anything to change.
- `"editor.inlayHints.enabled": "offUnlessPressed"` hides rust-analyzer's inline
  type hints unless you hold `Ctrl+Alt` (`Ctrl+Option` on a Mac). The hints are
  useful when learning, but make short code look busy; this way they're one key
  press away.
