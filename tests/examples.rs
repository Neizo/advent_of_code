// Expected values observed with the pre-migration code and repository examples.
use advent_of_code::{core::runner::Part, puzzles as registry};

#[test]
fn example_2025_day01() {
    let entry = registry::select(2025, 1).unwrap();
    let input = include_str!("fixtures/2025-day01.txt");
    let both = (entry.run)(2025, 1, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "3");
    assert_eq!(both.part2.unwrap().value, "6");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 1, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "6");
}

#[test]
fn example_2025_day02() {
    let entry = registry::select(2025, 2).unwrap();
    let input = include_str!("fixtures/2025-day02.txt");
    let both = (entry.run)(2025, 2, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "1227775554");
    assert_eq!(both.part2.unwrap().value, "4174379265");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 2, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "4174379265");
}

#[test]
fn example_2025_day03() {
    let entry = registry::select(2025, 3).unwrap();
    let input = include_str!("fixtures/2025-day03.txt");
    let both = (entry.run)(2025, 3, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "357");
    assert_eq!(both.part2.unwrap().value, "3121910778619");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 3, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "3121910778619");
}

#[test]
fn example_2025_day04() {
    let entry = registry::select(2025, 4).unwrap();
    let input = include_str!("fixtures/2025-day04.txt");
    let both = (entry.run)(2025, 4, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "13");
    assert_eq!(both.part2.unwrap().value, "43");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 4, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "43");
}

#[test]
fn example_2025_day05() {
    let entry = registry::select(2025, 5).unwrap();
    let input = include_str!("fixtures/2025-day05.txt");
    let both = (entry.run)(2025, 5, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "3");
    assert_eq!(both.part2.unwrap().value, "14");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 5, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "14");
}

#[test]
fn example_2025_day06() {
    let entry = registry::select(2025, 6).unwrap();
    let input = include_str!("fixtures/2025-day06.txt");
    let both = (entry.run)(2025, 6, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "4277556");
    assert_eq!(both.part2.unwrap().value, "3263827");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 6, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "3263827");
}

#[test]
fn example_2025_day07() {
    let entry = registry::select(2025, 7).unwrap();
    let input = include_str!("fixtures/2025-day07.txt");
    let both = (entry.run)(2025, 7, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "21");
    assert_eq!(both.part2.unwrap().value, "40");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 7, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "40");
}

#[test]
fn example_2025_day08() {
    let entry = registry::select(2025, 8).unwrap();
    let input = include_str!("fixtures/2025-day08.txt");
    let both = (entry.run)(2025, 8, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "500");
    assert_eq!(both.part2.unwrap().value, "25272");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 8, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "25272");
}

#[test]
fn example_2025_day09() {
    let entry = registry::select(2025, 9).unwrap();
    let input = include_str!("fixtures/2025-day09.txt");
    let both = (entry.run)(2025, 9, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "50");
    assert_eq!(both.part2.unwrap().value, "24");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 9, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "24");
}

#[test]
fn example_2025_day10() {
    let entry = registry::select(2025, 10).unwrap();
    let input = include_str!("fixtures/2025-day10.txt");
    let both = (entry.run)(2025, 10, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "7");
    assert_eq!(both.part2.unwrap().value, "33");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 10, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "33");
}

#[test]
fn example_2025_day11() {
    let entry = registry::select(2025, 11).unwrap();
    let input = include_str!("fixtures/2025-day11.txt");
    let both = (entry.run)(2025, 11, input, Part::Both).unwrap();
    assert_eq!(both.part1.unwrap().value, "5");
    assert_eq!(both.part2.unwrap().value, "0");
    // Part 2 is independently executable, without mutation by part 1.
    let second = (entry.run)(2025, 11, input, Part::Two).unwrap();
    assert!(second.part1.is_none());
    assert_eq!(second.part2.unwrap().value, "0");
}
