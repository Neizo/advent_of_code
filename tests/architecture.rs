use advent_of_code::{
    core::puzzle::Puzzle,
    core::runner::{run_puzzle, Part},
    puzzles as registry,
};
use std::{cell::Cell, collections::HashSet, io};

thread_local! { static PARSES: Cell<usize> = const { Cell::new(0) }; }
struct Probe;
impl Puzzle for Probe {
    type Parsed = i64;
    type Part1 = i64;
    type Part2 = String;
    fn parse(input: &str) -> io::Result<i64> {
        PARSES.with(|n| n.set(n.get() + 1));
        input
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
    fn part1(input: &i64) -> io::Result<i64> {
        if *input < 0 {
            Err(io::Error::new(io::ErrorKind::InvalidData, "negative"))
        } else {
            Ok(input + 1)
        }
    }
    fn part2(input: &i64) -> io::Result<String> {
        if *input == 0 {
            Err(io::Error::new(io::ErrorKind::InvalidData, "zero"))
        } else {
            Ok(format!("value={input}"))
        }
    }
}

#[test]
fn runner_parses_once_and_preserves_distinct_answer_types() {
    PARSES.with(|n| n.set(0));
    let result = run_puzzle::<Probe>(2025, 1, "42", Part::Both).unwrap();
    PARSES.with(|n| assert_eq!(n.get(), 1));
    assert_eq!(result.part1.unwrap().value, "43");
    assert_eq!(result.part2.unwrap().value, "value=42");
}

#[test]
fn errors_identify_year_day_and_stage() {
    for (input, stage) in [
        ("invalid", "parsing"),
        ("-1", "partie 1"),
        ("0", "partie 2"),
    ] {
        let error = run_puzzle::<Probe>(2024, 3, input, Part::Both).unwrap_err();
        assert_eq!((error.year, error.day, error.stage), (2024, 3, stage));
        assert_eq!(error.source.kind(), io::ErrorKind::InvalidData);
    }
    // Part 2 must not call failing part 1.
    let output = run_puzzle::<Probe>(2024, 3, "-1", Part::Two).unwrap();
    assert!(output.part1.is_none());
    assert_eq!(output.part2.unwrap().value, "value=-1");
}

#[test]
fn registry_has_unique_keys_and_exact_inventory() {
    let keys: HashSet<_> = registry::ENTRIES.iter().map(|e| (e.year, e.day)).collect();
    assert_eq!(keys.len(), registry::ENTRIES.len());
    let expected: HashSet<_> = [(2023, 10), (2024, 11), (2025, 12), (2026, 1)]
        .into_iter()
        .flat_map(|(year, count)| (1..=count).map(move |day| (year, day)))
        .collect();
    assert_eq!(keys, expected);
    assert!(registry::select(2024, 0)
        .err()
        .unwrap()
        .contains("hors plage"));
    assert!(registry::select(2024, 26)
        .err()
        .unwrap()
        .contains("hors plage"));
    assert!(registry::select(2022, 1)
        .err()
        .unwrap()
        .contains("année inconnue"));
    assert!(registry::select(2024, 12)
        .err()
        .unwrap()
        .contains("non implémenté"));
}

#[test]
fn incomplete_parts_are_not_fabricated_answers() {
    let entry = registry::select(2023, 6).unwrap();
    assert_eq!(entry.available, [true, false]);
    let error = (entry.run)(2023, 6, "", Part::Two).unwrap_err();
    assert_eq!(error.stage, "partie 2");
    assert_eq!(error.source.kind(), io::ErrorKind::Unsupported);
    let entry = registry::select(2025, 12).unwrap();
    assert_eq!(entry.available, [false, false]);
    assert!((entry.run)(2025, 12, "", Part::Both).is_err());
}

#[test]
fn year2026_day01_is_registered_as_a_skeleton() {
    let entry = registry::select(2026, 1).unwrap();
    assert_eq!(entry.available, [false, false]);
    for part in [Part::One, Part::Two, Part::Both] {
        let error = (entry.run)(2026, 1, "", part).unwrap_err();
        assert_eq!((error.year, error.day), (2026, 1));
        assert_eq!(error.source.kind(), io::ErrorKind::Unsupported);
    }
    assert!(registry::select(2026, 2).is_err());
}

#[test]
fn legacy_parser_panics_receive_context() {
    let entry = registry::select(2025, 3).unwrap();
    let error = (entry.run)(2025, 3, "invalid", Part::Both).unwrap_err();
    assert_eq!(error.stage, "parsing");
    assert_eq!(error.source.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn worksheet_preserves_spaces_blank_lines_and_line_endings() {
    use advent_of_code::puzzles::year2025::day06::Day06;
    let input = include_str!("fixtures/2025-day06.txt");
    let lf = input.replace("\r\n", "\n");
    for text in [lf.clone(), lf.replace('\n', "\r\n")] {
        let parsed = Day06::parse(&text).unwrap();
        assert_eq!(Day06::part1(&parsed).unwrap(), 4277556);
        assert_eq!(Day06::part2(&parsed).unwrap(), 3263827);
    }
}
