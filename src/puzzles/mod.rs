pub mod year2023;
pub mod year2024;
pub mod year2025;
pub mod year2026;

use crate::{
    core::puzzle::Puzzle,
    core::runner::{run_puzzle, Part, RunError, RunOutput},
};
use std::path::PathBuf;

pub struct Entry {
    pub year: u16,
    pub day: u8,
    pub available: [bool; 2],
    pub run: fn(u16, u8, &str, Part) -> Result<RunOutput, RunError>,
}
const fn entry<P: Puzzle>(year: u16, day: u8) -> Entry {
    Entry {
        year,
        day,
        available: P::AVAILABLE,
        run: run_puzzle::<P>,
    }
}
pub static ENTRIES: &[Entry] = &[
    entry::<crate::puzzles::year2023::day01::Day01>(2023, 1),
    entry::<crate::puzzles::year2023::day02::Day02>(2023, 2),
    entry::<crate::puzzles::year2023::day03::Day03>(2023, 3),
    entry::<crate::puzzles::year2023::day04::Day04>(2023, 4),
    entry::<crate::puzzles::year2023::day05::Day05>(2023, 5),
    entry::<crate::puzzles::year2023::day06::Day06>(2023, 6),
    entry::<crate::puzzles::year2023::day07::Day07>(2023, 7),
    entry::<crate::puzzles::year2023::day08::Day08>(2023, 8),
    entry::<crate::puzzles::year2023::day09::Day09>(2023, 9),
    entry::<crate::puzzles::year2023::day10::Day10>(2023, 10),
    entry::<crate::puzzles::year2024::day01::Day01>(2024, 1),
    entry::<crate::puzzles::year2024::day02::Day02>(2024, 2),
    entry::<crate::puzzles::year2024::day03::Day03>(2024, 3),
    entry::<crate::puzzles::year2024::day04::Day04>(2024, 4),
    entry::<crate::puzzles::year2024::day05::Day05>(2024, 5),
    entry::<crate::puzzles::year2024::day06::Day06>(2024, 6),
    entry::<crate::puzzles::year2024::day07::Day07>(2024, 7),
    entry::<crate::puzzles::year2024::day08::Day08>(2024, 8),
    entry::<crate::puzzles::year2024::day09::Day09>(2024, 9),
    entry::<crate::puzzles::year2024::day10::Day10>(2024, 10),
    entry::<crate::puzzles::year2024::day11::Day11>(2024, 11),
    entry::<crate::puzzles::year2025::day01::Day01>(2025, 1),
    entry::<crate::puzzles::year2025::day02::Day02>(2025, 2),
    entry::<crate::puzzles::year2025::day03::Day03>(2025, 3),
    entry::<crate::puzzles::year2025::day04::Day04>(2025, 4),
    entry::<crate::puzzles::year2025::day05::Day05>(2025, 5),
    entry::<crate::puzzles::year2025::day06::Day06>(2025, 6),
    entry::<crate::puzzles::year2025::day07::Day07>(2025, 7),
    entry::<crate::puzzles::year2025::day08::Day08>(2025, 8),
    entry::<crate::puzzles::year2025::day09::Day09>(2025, 9),
    entry::<crate::puzzles::year2025::day10::Day10>(2025, 10),
    entry::<crate::puzzles::year2025::day11::Day11>(2025, 11),
    entry::<crate::puzzles::year2025::day12::Day12>(2025, 12),
    entry::<crate::puzzles::year2026::day01::Day01>(2026, 1),
    entry::<crate::puzzles::year2026::day02::Day02>(2026, 2),
    entry::<crate::puzzles::year2026::day03::Day03>(2026, 3),
];

pub fn select(year: u16, day: u8) -> Result<&'static Entry, String> {
    if !(1..=25).contains(&day) {
        return Err("jour hors plage 1..=25".into());
    }
    if !ENTRIES.iter().any(|e| e.year == year) {
        return Err(format!("année inconnue : {year}"));
    }
    ENTRIES
        .iter()
        .find(|e| (e.year, e.day) == (year, day))
        .ok_or_else(|| format!("{year} jour {day} non implémenté"))
}

pub fn input_path(year: u16, day: u8) -> PathBuf {
    format!("inputs/{year}/day{day:02}.txt").into()
}
