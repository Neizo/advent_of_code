use std::collections::HashMap;

/*
* Utilisation d'une HashMap, a la fin au lieux d'avoir des millions de pierre dans un vecteur on en a quelque millier, ce qui rend les boucles vachement plus rapide
 */

pub fn parse_file(input: &str) -> HashMap<u128, usize> {
    input
        .split_whitespace()
        .map(|value| (value.parse::<u128>().unwrap(), 1))
        .collect::<HashMap<u128, usize>>()
}

// Compte les pierres après un certain nombre de clignements
fn enigme1(initial_stones: &HashMap<u128, usize>, blinks: usize) -> usize {
    let mut stones = initial_stones.clone();

    // Simulation des clignements
    for _ in 0..blinks {
        stones = update(&stones);
    }

    stones.values().sum()
}

fn update(old_stones: &HashMap<u128, usize>) -> HashMap<u128, usize> {
    let mut stones = HashMap::with_capacity(old_stones.len());
    for (&stone, &count_stone) in old_stones {
        match stone {
            0 => *stones.entry(1).or_default() += count_stone,
            _ => {
                let digits = stone.ilog10() + 1;
                if digits % 2 == 0 {
                    *stones.entry(stone % 10u128.pow(digits / 2)).or_default() += count_stone;
                    *stones.entry(stone / 10u128.pow(digits / 2)).or_default() += count_stone;
                } else {
                    *stones.entry(stone * 2024).or_default() += count_stone
                }
            }
        }
    }

    stones
}
pub struct Day11;
impl crate::core::puzzle::Puzzle for Day11 {
    type Parsed = HashMap<u128, usize>;
    type Part1 = usize;
    type Part2 = usize;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(parse_file(input))
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(enigme1(data, 25))
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(enigme1(data, 75))
    }
}
