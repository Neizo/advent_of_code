use regex::Regex;

fn parse_instructions(input: &str) -> Vec<(i64, i64, bool)> {
    let mut enabled = true;
    let mut start = 0;
    let text = input.to_owned() + "don't()";
    let mut ranges = Vec::new();
    for index in 0..text.len() {
        let sliced = &text[index..];
        if sliced.starts_with("do()") && !enabled {
            enabled = true;
            start = index;
        }
        if sliced.starts_with("don't()") && enabled {
            enabled = false;
            ranges.push((start, index));
        }
    }
    let regex = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();
    regex
        .captures_iter(input)
        .filter_map(|cap| {
            let position = cap.get(0)?.start();
            Some((
                cap.get(1)?.as_str().parse().ok()?,
                cap.get(2)?.as_str().parse().ok()?,
                ranges
                    .iter()
                    .any(|(start, end)| (*start..=*end).contains(&position)),
            ))
        })
        .collect()
}

pub struct Day03;
impl crate::core::puzzle::Puzzle for Day03 {
    type Parsed = Vec<(i64, i64, bool)>;
    type Part1 = i64;
    type Part2 = i64;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(parse_instructions(input))
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(data.iter().map(|(a, b, _)| a * b).sum())
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(data
            .iter()
            .filter(|(_, _, enabled)| *enabled)
            .map(|(a, b, _)| a * b)
            .sum())
    }
}
