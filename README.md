# aoc

A small Advent of Code harness in Rust: one crate, one command per day, no
dependencies. It scaffolds a solution file, downloads your input via `curl`,
runs a part against either the real input or the puzzle's example, and times it.

The harness deliberately does **not** contain puzzle text or a solver — the
solution files are yours to write.

## Requirements

- Rust **1.85 or newer** (edition 2024). If the build fails with confusing type
  errors, run `rustup update stable` first — an older toolchain produces
  misleading diagnostics rather than a clean version error.
- `curl` on `PATH` (used for input downloads).
- An Advent of Code session cookie (see [Setup](#setup)).

## Setup

1. Log in at <https://adventofcode.com> in a browser.
2. Open DevTools → Application/Storage → Cookies → `https://adventofcode.com`
   and copy the value of the `session` cookie.
3. Store it **outside the repo**, either as an environment variable:

   ```bash
   export AOC_SESSION='<cookie value>'
   ```

   or in a file the harness also checks:

   ```bash
   printf '%s' '<cookie value>' > ~/.aoc-session
   chmod 600 ~/.aoc-session
   ```

4. Optionally set a user agent. The AoC site asks that automated requests
   identify themselves, so prefer a real contact:

   ```bash
   export AOC_UA='github.com/you/aoc by you@example.com'
   ```

Treat the cookie like a password — it is a full session credential. Never commit
it, and don't paste it into a shared terminal buffer.

## Commands

| Command | Effect |
| --- | --- |
| `cargo run -- <day>` | Solve a day (default command; `run` is implied) |
| `cargo run -- run <day> -p 2` | Solve only part 2 |
| `cargo run -- run <day> -e` | Run against `dayNN.example.txt` |
| `cargo run -- new <day>` | Create `src/days/y2026/dNN.rs`, register it, create the example file |
| `cargo run -- fetch <day>` | Download your input to `inputs/2026/dayNN.txt` |
| `cargo run -- fetch <day> -f` | Re-download, overwriting an existing file |
| `cargo run -- open <day>` | Open the puzzle page in your browser |
| `cargo run -- list` | Show registered days and whether input/example exist |
| `cargo run -- --help` | Usage summary |

Any command that takes `<day>` also accepts an explicit year:
`cargo run -- new 2025 3`, `cargo run -- fetch 2025 3`,
`cargo run -- 2025 3 -e`. A bare year (`cargo run -- 2025`) is also accepted
where a year is meaningful. The default year is set by `DEFAULT_YEAR` in
`src/main.rs` — update it each December.

Flags: `-e`/`--example`, `-p`/`--part <1|2>`, `-f`/`--force`, `-h`/`--help`.

## Layout

```
  Cargo.toml
  rust-toolchain.toml
  .gitignore              # /target, /inputs
  templates/day.rs        # template used by `new`
  inputs/                 # gitignored
    2026/day01.txt              # your puzzle input (fetched)
    2026/day01.example.txt      # example input, pasted by hand
    2026/day01.example.answers  # optional expected answers, see below
  src/
    main.rs               # CLI: run / new / fetch / open / list
    aoc.rs                # paths, cookie lookup, download, open-in-browser
    days/
      mod.rs              # registry of solutions (patched by `new`)
      y2026/mod.rs
      y2026/d01.rs
```

Every solution file exposes two functions:

```rust
pub fn part1(input: &str) -> String
pub fn part2(input: &str) -> String
```

and the registry in `src/days/mod.rs` maps a `(year, day)` to those two
functions. `new` inserts the module declaration, the year module and the
registry entry for you — don't hand-edit around the `// [modules]`,
`// [years]` and `// [days]` markers, they're how the patching finds its place.

## Daily loop

```bash
cargo run -- new 1                 # scaffold + register
cargo run -- fetch 1               # download input
cargo run -- open 1                # read the puzzle
$EDITOR inputs/2026/day01.example.txt   # paste the examples
cargo run -- 1 -e                  # iterate against the examples
cargo run --release -- 1           # timing run on the real input
```

### Checking against example answers

Create `inputs/2026/day01.example.answers` (one per line, `part` prefix):

```
part1: 24000
part2: 45000
```

With `-e`, the harness compares your output to these and prints a ✔ or the
expected value on mismatch. Without the file it just prints your answer.

## Behaviour notes

- `run` prints the input byte length. If it looks like a few hundred bytes of
  HTML, your download failed and you saved an error page.
- Unimplemented parts panic (`todo!`/`unimplemented!` in the template).
  `run` catches those panics and prints `not implemented yet` instead of a
  backtrace.
- `fetch` uses `curl -f`, so a not-yet-unlocked puzzle or a stale cookie fails
  loudly and the partial file is deleted.
- `fetch` won't overwrite an existing input unless you pass `--force`.
- `release` builds keep `debug = 1` so panic locations stay readable.

## Committing

Keep `inputs/` out of git. The AoC site asks that repositories not redistribute
puzzle text or inputs; `.gitignore` covers `/inputs` wholesale. If you publish
your solutions, a bare `src/` tree is enough for anyone to run against their own
input.

## Adding to the harness

- **Shared parsing** (grids, `Point`, `Dir`, neighbours, tokenizing): add to
  `src/util.rs` once you've written the same code a third time.
- **Benchmarks**: put `criterion` benches in `benches/`, calling the same
  `part1`/`part2` fns.
- **Timing history**: append a CSV row in `run` if you want a month-long graph.
- **Another year**: nothing to configure — `new <year> <day>` creates the
  directory and both registration lines.

## Troubleshooting

| Symptom | Cause / fix |
| --- | --- |
| Bizarre type errors that don't match the source | Outdated toolchain. `rustup update stable`. |
| Errors on code that looks correct | Stale rust-analyzer diagnostics; trust `cargo build`, restart the server if needed. |
| `download failed`, puzzle is live | Cookie expired — re-copy `session`; or the day isn't unlocked yet. |
| `cannot read .../dayNN.txt` | Input not fetched. `cargo run -- fetch <day>`. |
| Answer looks like HTML | Saved a 404 page; refetch with `--force`. |
| `no solution registered for ...` | Run `cargo run -- new <day>`, or check the registry marker wasn't disturbed. |
