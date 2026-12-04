use advent_of_code::{core::runner::Part, puzzles as registry};
#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day01() {
    let entry = registry::select(2023, 1).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 1)).unwrap();
    let output = (entry.run)(2023, 1, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "54990");
    assert_eq!(output.part2.unwrap().value, "54473");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day02() {
    let entry = registry::select(2023, 2).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 2)).unwrap();
    let output = (entry.run)(2023, 2, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "2505");
    assert_eq!(output.part2.unwrap().value, "70265");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day03() {
    let entry = registry::select(2023, 3).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 3)).unwrap();
    let output = (entry.run)(2023, 3, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "525119");
    assert_eq!(output.part2.unwrap().value, "76504829");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day04() {
    let entry = registry::select(2023, 4).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 4)).unwrap();
    let output = (entry.run)(2023, 4, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "21213");
    assert_eq!(output.part2.unwrap().value, "8549735");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day05() {
    let entry = registry::select(2023, 5).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 5)).unwrap();
    let output = (entry.run)(2023, 5, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "227653707");
    assert_eq!(output.part2.unwrap().value, "78775051");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day06() {
    let entry = registry::select(2023, 6).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 6)).unwrap();
    let output = (entry.run)(2023, 6, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "160816");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day07() {
    let entry = registry::select(2023, 7).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 7)).unwrap();
    let output = (entry.run)(2023, 7, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "253205868");
    assert_eq!(output.part2.unwrap().value, "253907829");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day08() {
    let entry = registry::select(2023, 8).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 8)).unwrap();
    let output = (entry.run)(2023, 8, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "12169");
    assert_eq!(output.part2.unwrap().value, "12030780859469");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day09() {
    let entry = registry::select(2023, 9).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 9)).unwrap();
    let output = (entry.run)(2023, 9, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "1974913025");
    assert_eq!(output.part2.unwrap().value, "884");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2023_day10() {
    let entry = registry::select(2023, 10).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2023, 10)).unwrap();
    let output = (entry.run)(2023, 10, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "6778");
    assert_eq!(output.part2.unwrap().value, "98");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day01() {
    let entry = registry::select(2024, 1).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 1)).unwrap();
    let output = (entry.run)(2024, 1, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "2378066");
    assert_eq!(output.part2.unwrap().value, "18934359");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day02() {
    let entry = registry::select(2024, 2).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 2)).unwrap();
    let output = (entry.run)(2024, 2, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "686");
    assert_eq!(output.part2.unwrap().value, "717");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day03() {
    let entry = registry::select(2024, 3).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 3)).unwrap();
    let output = (entry.run)(2024, 3, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "183669043");
    assert_eq!(output.part2.unwrap().value, "59097164");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day04() {
    let entry = registry::select(2024, 4).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 4)).unwrap();
    let output = (entry.run)(2024, 4, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "2536");
    assert_eq!(output.part2.unwrap().value, "1875");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day05() {
    let entry = registry::select(2024, 5).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 5)).unwrap();
    let output = (entry.run)(2024, 5, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "5374");
    assert_eq!(output.part2.unwrap().value, "4260");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day06() {
    let entry = registry::select(2024, 6).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 6)).unwrap();
    let output = (entry.run)(2024, 6, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "4988");
    assert_eq!(output.part2.unwrap().value, "1697");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day07() {
    let entry = registry::select(2024, 7).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 7)).unwrap();
    let output = (entry.run)(2024, 7, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "1399219271639");
    assert_eq!(output.part2.unwrap().value, "275791737999003");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day08() {
    let entry = registry::select(2024, 8).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 8)).unwrap();
    let output = (entry.run)(2024, 8, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "7");
    assert_eq!(output.part2.unwrap().value, "7");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day09() {
    let entry = registry::select(2024, 9).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 9)).unwrap();
    let output = (entry.run)(2024, 9, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "6211348208140");
    assert_eq!(output.part2.unwrap().value, "6239783302560");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day10() {
    let entry = registry::select(2024, 10).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 10)).unwrap();
    let output = (entry.run)(2024, 10, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "461");
    assert_eq!(output.part2.unwrap().value, "875");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2024_day11() {
    let entry = registry::select(2024, 11).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2024, 11)).unwrap();
    let output = (entry.run)(2024, 11, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "183484");
    assert_eq!(output.part2.unwrap().value, "218817038947400");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day01() {
    let entry = registry::select(2025, 1).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 1)).unwrap();
    let output = (entry.run)(2025, 1, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "962");
    assert_eq!(output.part2.unwrap().value, "5782");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day02() {
    let entry = registry::select(2025, 2).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 2)).unwrap();
    let output = (entry.run)(2025, 2, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "55916882972");
    assert_eq!(output.part2.unwrap().value, "76169125915");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day03() {
    let entry = registry::select(2025, 3).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 3)).unwrap();
    let output = (entry.run)(2025, 3, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "16973");
    assert_eq!(output.part2.unwrap().value, "168027167146027");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day04() {
    let entry = registry::select(2025, 4).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 4)).unwrap();
    let output = (entry.run)(2025, 4, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "1493");
    assert_eq!(output.part2.unwrap().value, "9194");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day05() {
    let entry = registry::select(2025, 5).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 5)).unwrap();
    let output = (entry.run)(2025, 5, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "862");
    assert_eq!(output.part2.unwrap().value, "357907198933892");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day06() {
    let entry = registry::select(2025, 6).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 6)).unwrap();
    let output = (entry.run)(2025, 6, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "4076006202939");
    assert_eq!(output.part2.unwrap().value, "7903168391557");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day07() {
    let entry = registry::select(2025, 7).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 7)).unwrap();
    let output = (entry.run)(2025, 7, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "1698");
    assert_eq!(output.part2.unwrap().value, "95408386769474");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day08() {
    let entry = registry::select(2025, 8).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 8)).unwrap();
    let output = (entry.run)(2025, 8, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "131580");
    assert_eq!(output.part2.unwrap().value, "6844224");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day09() {
    let entry = registry::select(2025, 9).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 9)).unwrap();
    let output = (entry.run)(2025, 9, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "4777824480");
    assert_eq!(output.part2.unwrap().value, "1542119040");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day10() {
    let entry = registry::select(2025, 10).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 10)).unwrap();
    let output = (entry.run)(2025, 10, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "455");
    assert_eq!(output.part2.unwrap().value, "16958");
}

#[test]
#[ignore = "requires local puzzle inputs; observed legacy answers, not official verification"]
fn local_2025_day11() {
    let entry = registry::select(2025, 11).unwrap();
    let input = std::fs::read_to_string(registry::input_path(2025, 11)).unwrap();
    let output = (entry.run)(2025, 11, &input, Part::Both).unwrap();
    assert_eq!(output.part1.unwrap().value, "649");
    assert_eq!(output.part2.unwrap().value, "458948453421420");
}
