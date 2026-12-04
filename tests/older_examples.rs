// Small fragments of repository inputs; expected values measured before migration.
use advent_of_code::{core::puzzle::Puzzle, core::runner::Part, puzzles as registry};
#[test]
fn fragment_2023_day01() {
    let input = include_str!("fixtures/2023-day01-fragment.txt");
    let entry = registry::select(2023, 1).unwrap();
    let result = (entry.run)(2023, 1, input, Part::Both).unwrap();
    assert_eq!(result.part1.unwrap().value, "127");
    assert_eq!(result.part2.unwrap().value, "131");
    type Day = advent_of_code::puzzles::year2023::day01::Day01;
    let parsed = Day::parse(input).unwrap();
    assert_eq!(Day::part2(&parsed).unwrap().to_string(), "131");
    assert_eq!(Day::part1(&parsed).unwrap().to_string(), "127");
}

#[test]
fn fragment_2023_day09() {
    let input = include_str!("fixtures/2023-day09-fragment.txt");
    let entry = registry::select(2023, 9).unwrap();
    let result = (entry.run)(2023, 9, input, Part::Both).unwrap();
    assert_eq!(result.part1.unwrap().value, "14015749");
    assert_eq!(result.part2.unwrap().value, "35");
    type Day = advent_of_code::puzzles::year2023::day09::Day09;
    let parsed = Day::parse(input).unwrap();
    assert_eq!(Day::part2(&parsed).unwrap().to_string(), "35");
    assert_eq!(Day::part1(&parsed).unwrap().to_string(), "14015749");
}

#[test]
fn fragment_2024_day01() {
    let input = include_str!("fixtures/2024-day01-fragment.txt");
    let entry = registry::select(2024, 1).unwrap();
    let result = (entry.run)(2024, 1, input, Part::Both).unwrap();
    assert_eq!(result.part1.unwrap().value, "103871");
    assert_eq!(result.part2.unwrap().value, "0");
    type Day = advent_of_code::puzzles::year2024::day01::Day01;
    let parsed = Day::parse(input).unwrap();
    assert_eq!(Day::part2(&parsed).unwrap().to_string(), "0");
    assert_eq!(Day::part1(&parsed).unwrap().to_string(), "103871");
}

#[test]
fn fragment_2024_day02() {
    let input = include_str!("fixtures/2024-day02-fragment.txt");
    let entry = registry::select(2024, 2).unwrap();
    let result = (entry.run)(2024, 2, input, Part::Both).unwrap();
    assert_eq!(result.part1.unwrap().value, "0");
    assert_eq!(result.part2.unwrap().value, "3");
    type Day = advent_of_code::puzzles::year2024::day02::Day02;
    let parsed = Day::parse(input).unwrap();
    assert_eq!(Day::part2(&parsed).unwrap().to_string(), "3");
    assert_eq!(Day::part1(&parsed).unwrap().to_string(), "0");
}
