mod aoc;
mod days;

use std::{env, fs, path::Path, process::ExitCode, time::Instant};

const DEFAULT_YEAR: u32 = 2026;
const TEMPLATE: &str = include_str!("../templates/day.rs");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: &[String]) -> Result<(), String> {
    // `aoc 3` means `aoc run 3`; `aoc new 3` is a subcommand.
    let (cmd, rest) = match args.first() {
        Some(first) if !first.starts_with('-') && first.parse::<u32>().is_err() => {
            (first.as_str(), &args[1..])
        }
        _ => ("run", args),
    };

    let (mut part, mut example, mut force) = (None, false, false);
    let mut nums: Vec<u32> = Vec::new();

    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "-e" | "--example" => example = true,
            "-f" | "--force" => force = true,
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "-p" | "--part" => {
                i += 1;
                let v = rest.get(i).ok_or("`--part` needs a value (1 or 2)")?;
                part = Some(v.parse().map_err(|_| "`--part` must be 1 or 2")?);
            }
            other if other.starts_with('-') => return Err(format!("unknown flag `{other}`")),
            other => nums.push(
                other
                    .parse()
                    .map_err(|_| format!("expected a number, got `{other}`"))?,
            ),
        }
        i += 1;
    }

    let (year, day) = match nums.as_slice() {
        [] => (DEFAULT_YEAR, 0),
        [d] if *d <= 31 => (DEFAULT_YEAR, *d as u8),
        [y] => (*y, 0),
        [y, d] => (*y, *d as u8),
        _ => return Err("too many numbers; use `<year> <day>`".into()),
    };

    match cmd {
        "run" => {
            let day = need_day(day, "run")?;
            run(year, day, part, example)
        }
        "new" => new_day(year, need_day(day, "new")?),
        "fetch" => aoc::fetch_input(year, need_day(day, "fetch")?, force),
        "open" => {
            let day = need_day(day, "open")?;
            aoc::open_puzzle(year, day)
        }
        "list" | "ls" => list(),
        other => Err(format!("unknown command `{other}` (try `--help`)")),
    }
}

fn need_day(day: u8, cmd: &str) -> Result<u8, String> {
    if day == 0 {
        Err(format!("give a day, e.g. `cargo run -- {cmd} 1`"))
    } else {
        Ok(day)
    }
}

fn run(year: u32, day: u8, part: Option<u8>, example: bool) -> Result<(), String> {
    let Some(entry) = days::DAYS.iter().find(|d| d.year == year && d.day == day) else {
        return Err(format!(
            "no solution registered for {year} day {day:02} — run `cargo run -- new {day}`"
        ));
    };

    let input = aoc::read_input(year, day, example)?;
    let kind = if example { "example" } else { "input" };
    println!("{year} day {day:02} ({kind}, {} bytes)", input.len());

    let expected = if example {
        aoc::expected(year, day)
    } else {
        None
    };

    for p in [1u8, 2] {
        if part.is_some_and(|q| q != p) {
            continue;
        }
        let solve = if p == 1 { entry.part1 } else { entry.part2 };
        let start = Instant::now();
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| solve(&input)));
        let elapsed = start.elapsed();

        match got {
            Ok(answer) => {
                let verdict = match expected
                    .as_ref()
                    .and_then(|v| v.iter().find(|(k, _)| *k == p))
                {
                    Some((_, want)) if want == &answer => "  ✔ matches example answer",
                    Some((_, want)) => {
                        println!("  part {p}: {answer}   [{elapsed:.2?}]");
                        println!("         ✘ expected {want} for the example");
                        continue;
                    }
                    None => "",
                };
                println!("  part {p}: {answer}   [{elapsed:.2?}]{verdict}");
            }
            Err(_) => println!("  part {p}: not implemented yet"),
        }
    }
    Ok(())
}

fn new_day(year: u32, day: u8) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("src/days").join(format!("y{year}"));
    let file = dir.join(format!("d{day:02}.rs"));

    if file.exists() {
        return Err(format!("{} already exists", file.display()));
    }
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;

    let src = TEMPLATE
        .replace("{{YEAR}}", &year.to_string())
        .replace("{{DAY_PAD}}", &format!("{day:02}"))
        .replace("{{DAY}}", &day.to_string());
    fs::write(&file, src).map_err(|e| format!("{}: {e}", file.display()))?;

    let year_mod = dir.join("mod.rs");
    if !year_mod.exists() {
        fs::write(&year_mod, format!("//! Year {year}.\n\n// [modules]\n"))
            .map_err(|e| format!("{}: {e}", year_mod.display()))?;
    }

    ensure_line(&year_mod, "// [modules]", &format!("pub mod d{day:02};"))?;
    ensure_line(
        &root.join("src/days/mod.rs"),
        "// [years]",
        &format!("pub mod y{year};"),
    )?;
    ensure_line(
        &root.join("src/days/mod.rs"),
        "// [days]",
        &format!(
            "Day {{ year: {year}, day: {day}, \
             part1: y{year}::d{day:02}::part1, part2: y{year}::d{day:02}::part2 }},"
        ),
    )?;

    // Placeholder for the puzzle's examples, which you copy by hand.
    let ex = aoc::example_path(year, day);
    if let Some(parent) = ex.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    if !ex.exists() {
        fs::write(&ex, "").map_err(|e| format!("{}: {e}", ex.display()))?;
    }

    println!("created {}", file.display());
    println!("next: paste the puzzle examples into {}", ex.display());
    Ok(())
}

/// Insert `line` immediately before the first occurrence of `marker`.
fn ensure_line(path: &Path, marker: &str, line: &str) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if text.lines().any(|l| l.trim() == line.trim()) {
        return Ok(());
    }
    let pos = text
        .find(marker)
        .ok_or_else(|| format!("{}: missing marker `{marker}`", path.display()))?;

    let mut out = String::with_capacity(text.len() + line.len() + 2);
    out.push_str(&text[..pos]);
    out.push_str(line);
    out.push('\n');
    out.push_str(&text[pos..]);
    fs::write(path, out).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("  patched {}", path.display());
    Ok(())
}

fn list() -> Result<(), String> {
    if days::DAYS.is_empty() {
        println!("no solutions yet — `cargo run -- new 1`");
        return Ok(());
    }
    let mark = |b: bool| if b { "✔" } else { "·" };
    for d in days::DAYS {
        println!(
            "{:>4} day {:02}   input {}   example {}",
            d.year,
            d.day,
            mark(aoc::input_path(d.year, d.day).exists()),
            mark(aoc::example_path(d.year, d.day).exists()),
        );
    }
    Ok(())
}

fn print_help() {
    println!(
        "\
aoc — Advent of Code harness

  run   [year] <day> [-p 1|2] [-e]   solve (default command)
  new   [year] <day>                 scaffold a day + register it
  fetch [year] <day> [-f]            download your input (~/.aoc-session)
  open  [year] <day>                 puzzle page in the browser
  list                               registered days and what's on disk

  year defaults to {DEFAULT_YEAR}; `-e` uses dayNN.example.txt
  setup: export AOC_SESSION=...   (or write it to ~/.aoc-session)
         export AOC_UA='github.com/you/aoc by you@example.com'"
    );
}
