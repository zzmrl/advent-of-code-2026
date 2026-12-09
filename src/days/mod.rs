//! Registry of every solution. `cargo run -- new <day>` appends to this file.

pub mod y2026;
// [years]

pub type Solve = fn(&str) -> String;

pub struct Day {
    pub year: u32,
    pub day: u8,
    pub part1: Solve,
    pub part2: Solve,
}

pub static DAYS: &[Day] = &[
    Day { year: 2026, day: 1, part1: y2026::d01::part1, part2: y2026::d01::part2 },
Day { year: 2026, day: 2, part1: y2026::d02::part1, part2: y2026::d02::part2 },
// [days]
];
