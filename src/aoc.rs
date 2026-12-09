use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn inputs(year: u32) -> PathBuf {
    root().join("inputs").join(year.to_string())
}

pub fn input_path(year: u32, day: u8) -> PathBuf {
    inputs(year).join(format!("day{day:02}.txt"))
}

pub fn example_path(year: u32, day: u8) -> PathBuf {
    inputs(year).join(format!("day{day:02}.example.txt"))
}

pub fn answers_path(year: u32, day: u8) -> PathBuf {
    inputs(year).join(format!("day{day:02}.example.answers"))
}

pub fn read_input(year: u32, day: u8, example: bool) -> Result<String, String> {
    let path = if example {
        example_path(year, day)
    } else {
        input_path(year, day)
    };
    fs::read_to_string(&path).map_err(|e| {
        format!(
            "cannot read {}: {e}\n  hint: `cargo run -- fetch {year} {day}` for the real input, \
             or paste the examples into that file",
            path.display()
        )
    })
}

/// Lines like `part1: 24000` in `dayNN.example.answers`. Optional; only used with `--example`.
pub fn expected(year: u32, day: u8) -> Option<Vec<(u8, String)>> {
    let text = fs::read_to_string(answers_path(year, day)).ok()?;
    let v: Vec<(u8, String)> = text
        .lines()
        .filter_map(|line| {
            let (k, v) = line.split_once(':')?;
            let part = k.trim().trim_start_matches("part").parse().ok()?;
            Some((part, v.trim().to_string()))
        })
        .collect();
    (!v.is_empty()).then_some(v)
}

fn session_cookie() -> Result<String, String> {
    if let Ok(c) = env::var("AOC_SESSION") {
        let c = c.trim();
        if !c.is_empty() {
            return Ok(c.to_string());
        }
    }
    let home = env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .map_err(|_| "no HOME set".to_string())?;
    for p in [
        Path::new(&home).join(".aoc-session"),
        Path::new(&home).join(".config/aoc/session"),
    ] {
        if let Ok(s) = fs::read_to_string(&p) {
            let s = s.trim();
            if !s.is_empty() {
                return Ok(s.to_string());
            }
        }
    }
    Err("no session cookie. Set AOC_SESSION, or write it to ~/.aoc-session (chmod 600).".into())
}

pub fn fetch_input(year: u32, day: u8, force: bool) -> Result<(), String> {
    let dest = input_path(year, day);
    if dest.exists() && !force {
        println!("already have {} (use --force to refetch)", dest.display());
        return Ok(());
    }

    let cookie = session_cookie()?;
    let ua = env::var("AOC_UA").unwrap_or_else(|_| {
        "aoc-rust-harness (set AOC_UA to your email or github handle)".to_string()
    });
    if let Some(dir) = dest.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }

    let status = Command::new("curl")
        .arg("-sS")
        .arg("-f") // fail loudly on 4xx: not unlocked / bad cookie
        .arg("--compressed")
        .arg("-A")
        .arg(&ua)
        .arg("-H")
        .arg(format!("cookie: session={cookie}"))
        .arg("-o")
        .arg(&dest)
        .arg(format!("https://adventofcode.com/{year}/day/{day}/input"))
        .status()
        .map_err(|e| format!("could not run curl: {e}"))?;

    if status.success() {
        println!("saved {}", dest.display());
        Ok(())
    } else {
        let _ = fs::remove_file(&dest); // don't leave a half-written 404 body
        Err(format!(
            "download failed ({status}); is the puzzle unlocked yet, and is the cookie fresh?"
        ))
    }
}

pub fn open_puzzle(year: u32, day: u8) -> Result<(), String> {
    let url = format!("https://adventofcode.com/{year}/day/{day}");
    let (cmd, extra): (&str, &[&str]) = if cfg!(target_os = "macos") {
        ("open", &[])
    } else if cfg!(windows) {
        ("cmd", &["/C", "start", ""])
    } else {
        ("xdg-open", &[])
    };
    Command::new(cmd)
        .args(extra)
        .arg(&url)
        .status()
        .map_err(|e| format!("could not launch a browser: {e}"))?;
    Ok(())
}
