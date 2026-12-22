# 2026-12-22 — Day 2 part 2 review

Part 2 is solved and was accepted on the AoC site. The README's Progress table
now has both stars for day 2, plus the new Rust topics. Claude reviewed the
uncommitted changes to `src/bin/day02.rs`. The review covered structure and Rust
idioms only, not how to solve the puzzle. All 10 tests pass, `cargo fmt --check`
is clean, and Clippy reports one warning.

New in part 2: `rearrange` builds a new program from `get_optimal_order` and
`count_frequencies` (the same idea as Day 1's function, with `char` keys), and
`part2` traverses the result. There's a table-driven test that loops over cases,
with a comment explaining why it was chosen over the `test_case` crate.

## Things to fix

- **Part 2 skips the input validation.** `rearrange` only walks over the
  pattern's characters, so a character that isn't in the pattern is silently
  dropped, and the rearranged program then passes `traverse`'s checks.
  `part2("rx")` returns `Ok(6)` instead of an error. An empty pattern is worse:
  `pattern.len() - 1` underflows and `&pattern[0..1]` is out of range, so
  `rearrange("", ...)` panics. Fix: move the two checks into a
  `validate(pattern, program) -> Result<(), String>` that both `traverse` and
  `rearrange` (now returning `Result<String, String>`) call, and use `?` in
  `part2`. A test like `part2_rejects_unknown_characters` would catch it.
- **The test examples come from the puzzle page again.** `test_rearange_program`
  uses the real `PATTERN` with what look like the puzzle's example programs and
  answers. Same fix as part 1: hand-written cases with `ABC`, whose expected
  values can be worked out by hand.
- **Clippy `let_and_return`** in `get_optimal_order`: return the expression
  directly.

## Idioms

- **Byte slicing.** `&pattern[0..1]` and `&reversed[0..len - 1]` index *bytes*.
  That works for ASCII but panics if a slice boundary falls inside a multi-byte
  character, and on an empty string. An iterator version doesn't need indexes or
  the intermediate `reversed` `String`:
  `pattern.chars().take(1).chain(pattern.chars().skip(1).rev()).collect()`.
  It returns `""` for an empty pattern instead of panicking.
- **`char` as a variable name** shadows the name of the primitive type. It's
  legal, but confusing to read; `c` or `waypoint` is clearer.
- **Repeating a `char`.** `str::repeat(&char.to_string(), *amount)` allocates two
  `String`s per character. `rearranged.extend(std::iter::repeat_n(c, amount))`
  pushes the characters directly, and `if let Some(&amount)` takes the count out
  of the reference so no `*` is needed. `let length` is only used once.
- **`.as_str()`** in `part2`: `&rearrange(...)` does the same through deref
  coercion (`&String` → `&str`).
- **Doc comment on `get_optimal_order`:** "put the last char first" reads as if
  it means the last character of the *pattern*. It's the pattern's first
  character, which is also the last one of the reversed string. Saying "the
  starting waypoint" avoids the ambiguity. The first line also needs a full stop,
  as does `count_frequencies`'s.

## Tests

- **Table-driven test:** a good choice without extra crates. Downsides: the first
  failing case stops the test, and the failure doesn't say which case it was.
  Adding a message fixes the second:
  `assert_eq!(rearrange(ABC, program), expected, "program {program:?}");`.
- **`find_optimal_order`** asserts on `PATTERN` and on `.rev()`, which tests the
  standard library rather than your code. `assert_eq!(get_optimal_order(ABC),
  "acb")` is enough, plus an empty pattern once it no longer panics.
- **`count_frequencies_of_steps_in_program`:** comparing with
  `HashMap::from([...])` is the right approach. More precisely than "value
  semantics": `HashMap`'s `==` checks for the same keys with equal values,
  whatever the order.
- **Names and spelling:** the `test_` prefix is redundant inside `mod test`.
  Fixed before the first commit, along with the `rearanged` spellings: the test
  is now `rearrange_program`.

## Shared code

`count_frequencies` now exists in day 1 and day 2, differing only in the key
type. That's the point the README planned for a `src/lib.rs`. A generic version,
`fn count_frequencies<T: Hash + Eq>(items: impl IntoIterator<Item = T>) ->
HashMap<T, usize>`, would work for `&[i32]` (with `.iter().copied()`) and for
`str::chars()`. It's optional, and a good lesson in generics and trait bounds
when you have time.

## Plan: two commits

1. **Part 2 as it is, minus the puzzle examples.** The only change before the
   first commit: `test_rearange_program` and
   `count_frequencies_of_steps_in_program` use hand-written programs with `ABC`
   instead of the puzzle page's examples. Each case lists the program, its
   distance, the rearranged program and its distance, and every value can be
   checked by hand against the `ABC` distances in the test module's comment
   (a=0 b=1 c=2 a=3 ...). An empty program is one of the cases. Claude checked
   the new cases against the current code: all 10 tests pass.
2. **Fixes and refactoring, in a separate commit**, so that the history and this
   journal show each step: validation in `part2`, the idioms above, test names
   and spelling, and maybe `count_frequencies` in `src/lib.rs`.

## Refactoring, step by step

Part 2 was committed as `6248dd5` ("Solve day 2 part 2"). The fixes above are
done in small steps after it.

1. **Validation in part 2.** The two checks moved out of `traverse` into
   `validate(pattern, program) -> Result<(), String>`. `traverse` and
   `rearrange` both call it with `?`, `rearrange` returns
   `Result<String, String>`, and `part2` uses `?` on it. The new test
   `part2_rejects_unknown_characters` checks the exact error, and the tests are
   grouped under `// --- Part 1 ---` and `// --- Part 2 ---` comments.
   `rearrange("", "a")` now returns `Err("the pattern is empty")` instead of
   panicking. All 11 tests pass, `cargo fmt --check` is clean, and Clippy only
   reports the planned `let_and_return`.

   Review notes:
   - **`unwrap_or_default()` in the table-driven test hides errors.** If
     `rearrange` returned an `Err`, it would become `""`, and the `("", 0, "",
     0)` case would still pass. In a test it's better for an error to fail
     loudly: `.unwrap()`, or compare the whole `Result` with
     `assert_eq!(rearrange(ABC, program).as_deref(), Ok(rearranged))`.
     `as_deref()` turns `Result<String, String>` into `Result<&str, &String>`,
     so it can be compared with the `&str` from the table.
   - **Doc comments:** `validate` has none yet, and `rearrange` now returns a
     `Result`, so it should get an `# Errors` section like `traverse`. Both can
     say "see `validate`" instead of repeating the rules.
   - **A test for the empty pattern in part 2:**
     `assert!(rearrange("", "a").is_err())` (or the exact error) shows the
     panic is gone.
   - In `part2` the input is now validated twice, once in `rearrange` and once
     in `traverse`. That's fine: the checks are cheap, and each function stays
     safe when it's called on its own.

   **Follow-up, all done:** `validate` has a doc comment with the `# Errors`
   rules, `traverse` and `rearrange` point to it, the table-driven test compares
   with `.as_deref()`, and `let length` is gone. The `part2` test was replaced
   by two `rearrange` tests (empty pattern, unknown character) that check the
   exact errors, which test the cause instead of going through `part2`. 12 tests
   pass, `cargo fmt --check` is clean, and Clippy still only reports
   `let_and_return`. One tip: writing ``See [`validate`].`` instead of
   `See validate` makes it an *intra-doc link*, which rust-analyzer and
   `cargo doc` turn into a clickable link to the function.

   Committed as `98cafda` ("Validate input in day 2 part 2").

2. **`get_optimal_order` without byte slicing.** The one-liner Claude suggested
   in the review, `pattern.chars().take(1).chain(pattern.chars().skip(1).rev())`,
   doesn't compile, and Claude hadn't tried it before suggesting it:

   ```
   error[E0277]: the trait bound `Chars<'_>: ExactSizeIterator` is not satisfied
     = note: required for `Skip<Chars<'_>>` to implement `DoubleEndedIterator`
   ```

   Why: `rev()` needs an iterator that can be read from the back
   (`DoubleEndedIterator`). `Chars` can do that, but `Skip` only can if it also
   knows its exact length (`ExactSizeIterator`), so it knows where the skipped
   part ends when coming from the back. `Chars` can't know its length without
   walking the string, since UTF-8 characters are 1 to 4 bytes long.

   The interim version collected into three `String`s (`first`, `rest`,
   `reversed`). For six characters the cost doesn't matter, but it's harder to
   read than it needs to be. Working version, checked with `""`, `"a"`, `"abc"`,
   the real pattern and a non-ASCII string:

   ```rust
   let mut chars = pattern.chars();
   let first = chars.next();
   first.into_iter().chain(chars.rev()).collect()
   ```

   `next()` takes the first character off the front, and `rev()` reads what's
   left from the back. Both work on the same `Chars`, which is a
   `DoubleEndedIterator`, so no `skip` is needed. `Option` is an iterator of
   zero or one items, so `first.into_iter()` handles the empty pattern without
   an `if`, and the result is just `""`.

   Done: `get_optimal_order` uses the `next()` + `rev()` version, with comments.
   12 tests pass, `cargo fmt --check` is clean, and Clippy (pedantic too) has
   nothing left to report, now that `let_and_return` is gone with the old code.
   Suggested for the same commit, since it tests this function: replace the
   `find_optimal_order` test with `get_optimal_order(ABC) == "acb"` and
   `get_optimal_order("") == ""`. Typo in a comment: `fhe` → `the`.

   Final check before committing: the `find_optimal_order` test was replaced by
   `optimal_order` (`ABC` and the empty pattern), and the comment above the
   table-driven test now mentions a caveat. 12 tests pass, and `cargo fmt` and
   pedantic Clippy are clean. On the caveat's wording: "tested in order" is true,
   but the drawback is what follows from it. The first failing case stops the
   test, so later cases don't run, and the failure doesn't say which case it
   was until the asserts get a message.

   Committed as `1c3e590` ("Use iterators in get_optimal_order").

3. **Tidying `rearrange` and the doc comments.** The loop variable is now
   `waypoint` instead of `char`, and `rearranged.extend(iter::repeat_n(waypoint,
   *amount))` replaces building a `String` per character with `str::repeat`.
   `use std::iter` follows the book's "import the module" style, like `fs`.
   `get_optimal_order`'s doc comment is now a single sentence ending in a full
   stop. The longer explanation, with the ambiguous "put the last char first",
   was removed. 12 tests pass, and `cargo fmt` and pedantic Clippy are clean.

   Review notes:
   - With the explanation gone, nothing says what the order *looks like*. One
     line describing the code (not the puzzle) would help, e.g. "The starting
     waypoint comes first, followed by the rest of the pattern in reverse."
   - `count_frequencies`'s first line runs over two lines and has no full stop.
     The README asks for one short sentence: for example "Counts how many times
     each character appears in `program`." Also "except from" → "except for",
     and `day01.rs` in backticks.

   Both doc comments fixed: `get_optimal_order` describes the order it builds,
   and `count_frequencies` starts with one short sentence. Tests, `cargo fmt`
   and pedantic Clippy are all clean. Ready to commit.

   Committed as `b9948de` ("Tidy up rearrange and doc comments").

4. **Test messages and comments.** Each `assert_eq!` in the table-driven test
   has a message naming the function and the program (`"rearrange {program:?}"`).
   The `HashMap` comment now says what `==` actually compares: the same keys with
   equal values, in any order. 12 tests pass, and `cargo fmt` and pedantic Clippy
   are clean. To see the message in action, Claude changed one expected value on
   a copy, and the failure then reads:

   ```
   assertion `left == right` failed: rearrange "cbcb"
     left: Ok("ccbb")
    right: Ok("cbbb")
   ```

   That finishes the list from the part 2 review. Only the optional step is
   left: a generic `count_frequencies` in `src/lib.rs`, shared by days 1 and 2.

## Day titles in the output

Each day's `main` now starts by printing `Day NN - <title>` with an underline of
`=` the same length, before the input is read, so an input error also appears
under the right day. The title is written twice per file (in the `//!` comment
and in `main`), since doc comments aren't available at runtime. A shared
`print_title` helper can come with `src/lib.rs` later. All tests pass for both
days, and `cargo fmt` and Clippy are clean.

Decided: two-digit day numbers everywhere, matching the file names and the
README's Progress table. The `//!` headers now say `Day 01:` and `Day 02:`, and
the README's example says `//! Day 01: <puzzle title>`. Claude made the
`day02.rs` header and README changes on request.

Tip: `"=".repeat(title.len())` would keep the underline in sync with the title,
but only if the title is in a variable. For two days, typing it is fine.
