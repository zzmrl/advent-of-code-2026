//! Advent of Code 2026, day 1 — <https://adventofcode.com/2026/day/1>
//!
//! Example input (hand-copied from the puzzle, never committed):
//! `inputs/2026/day01.example.txt`

use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let mut counts = HashMap::new();
    for line in input.lines() {
        counts.entry(line).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut v: Vec<_> = counts.iter().collect();
    v.sort_by(|a, b| a.1.cmp(b.1).reverse());
    v.truncate(3);
    v.iter()
        .map(|(k, _v)| k.parse::<u64>().unwrap())
        .product::<u64>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let mut counts = HashMap::new();
    for line in input.lines() {
        counts.entry(line).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut v: Vec<_> = counts.iter().collect();
    v.sort_by(|a, b| a.1.cmp(b.1));
    v.truncate(3);
    v.iter()
        .map(|(k, _v)| k.parse::<u64>().unwrap())
        .product::<u64>()
        .to_string()
}
