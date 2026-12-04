use io::Result;
use std::io;

fn parse_line(line: &str) -> Result<(Vec<u32>, Vec<u32>)> {
    let cards_numbers: Vec<&str> = line
        .split(':')
        .collect::<Vec<&str>>()
        .last()
        .unwrap()
        .split('|')
        .collect();

    Ok((
        extract_numbers(cards_numbers[0])?,
        extract_numbers(cards_numbers[1])?,
    ))
}

fn extract_numbers(card_numbers: &str) -> Result<Vec<u32>> {
    let mut numbers = vec![];

    //card_numbers.trim().split(' ').map(|number| number.parse::<u32>()).collect::<Vec<u32>>();

    for number in card_numbers.trim().split(' ') {
        if number == "" || number == " " {
            continue;
        };
        numbers.push(number.parse::<u32>().unwrap())
    }

    Ok(numbers)
}

fn matches(cards: &[(Vec<u32>, Vec<u32>)]) -> Vec<usize> {
    cards
        .iter()
        .map(|(winning, numbers)| {
            winning
                .iter()
                .filter_map(|n| numbers.iter().position(|v| v == n))
                .count()
        })
        .collect()
}

pub struct Day04;
impl crate::core::puzzle::Puzzle for Day04 {
    type Parsed = Vec<(Vec<u32>, Vec<u32>)>;
    type Part1 = u32;
    type Part2 = u32;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        input.lines().map(parse_line).collect()
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(matches(data)
            .iter()
            .filter(|n| **n > 0)
            .map(|n| 2u32.pow((*n - 1) as u32))
            .sum())
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        let mut count = vec![0u32; data.len()];
        for (i, n) in matches(data).into_iter().enumerate() {
            count[i] += 1;
            for offset in 1..=n {
                count[i + offset] += count[i];
            }
        }
        Ok(count.iter().sum())
    }
}
