//! Advent of Code 2026, day 2 — <https://adventofcode.com/2026/day/2>
//!
//! Example input (hand-copied from the puzzle, never committed):
//! `inputs/2026/day02.example.txt`

fn idx(c: char) -> Option<usize> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn dist(from: usize, to: usize) -> u64 {
    let d = ((to + 6 - from) % 6) as u64;
    if d == 0 { 6 } else { d as u64 }
}

pub fn part1(input: &str) -> String {
    let mut pos = 0usize;
    let mut total = 0u64;
    for c in input.chars() {
        let Some(t) = idx(c) else { continue };
        total += dist(pos, t);
        pos = t;
    }
    total.to_string()
}

pub fn part2(input: &str) -> String {
    let mut counts = [0u32; 6];
    let mut n = 0u32;
    for c in input.chars() {
        if let Some(i) = idx(c) {
            counts[i] += 1;
            n += 1;
        }
    }

    let mut pos = 0usize;
    let mut total = 0u64;
    for _ in 0..n {
        for back in 0..6 {
            let cand = (pos + 6 - back) % 6;
            if counts[cand] > 0 {
                counts[cand] -= 1;
                total += (6 - back) as u64;
                pos = cand;
                break;
            }
        }
    }
    total.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), "32");
        assert_eq!(part2("vrvbvg"), "33");
        assert_eq!(part2("groovyyoyo"), "55");
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}
