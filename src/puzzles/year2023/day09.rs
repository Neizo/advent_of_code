fn extract_number(line: &str) -> Vec<i64> {
    line.trim()
        .split_whitespace()
        .map(|value_str| value_str.parse::<i64>().unwrap())
        .collect::<Vec<i64>>()
}

fn part_1(numbers: &Vec<Vec<i64>>) -> i64 {
    numbers
        .iter()
        .map(|vec_element| vec_element.last().unwrap() + extract_diff(&vec_element))
        .collect::<Vec<i64>>()
        .iter()
        .sum()
}

fn extract_diff(numbers: &Vec<i64>) -> i64 {
    let diffs = (1..numbers.len())
        .map(|indx| numbers[indx] - numbers[indx - 1])
        .collect::<Vec<i64>>();

    if diffs.iter().any(|&diff| diff != 0) {
        return diffs.last().unwrap() + extract_diff(&diffs);
    }

    0i64
}

fn part_2(numbers: &Vec<Vec<i64>>) -> i64 {
    let mut sum = 0;

    for mut number in numbers.clone() {
        number.reverse();
        sum += number.last().unwrap() + extract_diff(&number);
    }

    sum
}
pub struct Day09;
impl crate::core::puzzle::Puzzle for Day09 {
    type Parsed = Vec<Vec<i64>>;
    type Part1 = i64;
    type Part2 = i64;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(input.lines().map(extract_number).collect())
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(part_1(data))
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(part_2(data))
    }
}
