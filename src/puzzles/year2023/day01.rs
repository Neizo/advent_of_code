pub fn enigme1(_line: &str) -> u32 {
    get_response(
        &_line
            .chars()
            .filter_map(|char| char.to_digit(10))
            .collect::<Vec<_>>(),
    )
}

fn get_response(numbers: &[u32]) -> u32 {
    match numbers.len() {
        0 => 0,
        1 => numbers.first().unwrap() * 11,
        _ => numbers.first().unwrap() * 10 + numbers.last().unwrap(),
    }
}

pub fn enigme2(line: &str) -> u32 {
    get_response(&word_digits(line))
}

fn word_digits(line: &str) -> Vec<u32> {
    let words = [
        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "zero", "one", "two", "three", "four",
        "five", "six", "seven", "eight", "nine",
    ];
    line.chars()
        .enumerate()
        .filter_map(|(indx, _)| {
            words
                .iter()
                .position(|&word| line[indx..].starts_with(word))
        })
        .collect::<Vec<usize>>()
        .iter()
        .map(|idx| (idx % 10) as u32)
        .collect::<Vec<u32>>()
}

pub struct CalibrationLine {
    digits: Vec<u32>,
    word_digits: Vec<u32>,
}
pub struct Day01;
impl crate::core::puzzle::Puzzle for Day01 {
    type Parsed = Vec<CalibrationLine>;
    type Part1 = u32;
    type Part2 = u32;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(input
            .lines()
            .map(|line| CalibrationLine {
                digits: line.chars().filter_map(|c| c.to_digit(10)).collect(),
                word_digits: word_digits(line),
            })
            .collect())
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(data.iter().map(|line| get_response(&line.digits)).sum())
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(data
            .iter()
            .map(|line| get_response(&line.word_digits))
            .sum())
    }
}
