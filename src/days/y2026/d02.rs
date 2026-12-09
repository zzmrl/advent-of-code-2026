//! Advent of Code 2026, day 2 — <https://adventofcode.com/2026/day/2>
//!
//! Example input (hand-copied from the puzzle, never committed):
//! `inputs/2026/day02.example.txt`

use std::collections::HashMap;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part1(input: &str) -> String {
    let mut waypoints = WAYPOINTS.into_iter().cycle();
    waypoints.next();
    let mut total = 0u64;
    for color in input.chars().filter(|x| x.is_alphabetic()) {
        let mut distance = 0u64;
        while let Some(waypoint) = waypoints.next() {
            distance += 1;
            if waypoint == color {
                break;
            }
        }
        total += distance;
    }
    total.to_string()
}

pub fn part2(input: &str) -> String {
    let mut waypoints = WAYPOINTS.into_iter().cycle();
    waypoints.next();
    let mut color_counts = HashMap::new();
    for color in input.chars().filter(|x| x.is_alphabetic()) {
        color_counts
            .entry(color)
            .and_modify(|c| *c += 1)
            .or_insert(1);
    }
    let mut total = 0u64;
    for (color, count) in color_counts.iter() {
        todo!()
    }
    total.to_string()
}
