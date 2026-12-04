use std::collections::HashMap;
use crate::core::puzzle::{Puzzle};
use std::io;

pub struct Day01;

impl Puzzle for Day01 {
    type Parsed = HashMap<u32, u32>;
    type Part1 = u32;
    type Part2 = u32;

    // Passer chaque indicateur à true lorsque la partie correspondante est prête.
    const AVAILABLE: [bool; 2] = [true, true];

    fn parse(input: &str) -> io::Result<Self::Parsed> {
        let mut map: HashMap<u32, u32> = HashMap::new();
        for line in input.lines() {
            let n = line.parse::<u32>().unwrap();
            *map.entry(n).or_insert(0) += 1;
        }

        Ok(map)
    }

    fn part1(_input: &Self::Parsed) -> io::Result<Self::Part1> {
        let mut sorted : Vec<_> = _input.into_iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(&a.1));

        Ok(sorted.iter()
               .take(3)
               .map(|(count, _)| *count)
               .product())
    }

    fn part2(_input: &Self::Parsed) -> io::Result<Self::Part2> {
        let mut sorted : Vec<_> = _input.into_iter().collect();
        sorted.sort_by(|a, b| a.1.cmp(&b.1));
        Ok(sorted.iter()
            .take(3)
            .map(|(count, _)| *count)
            .product())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Inclure l'exemple à la compilation, depuis la racine du package.
    const EXEMPLE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/2026/examples/day01.txt"
    ));

    // Compléter le fichier d'exemple et la réponse attendue, puis retirer #[ignore].
    #[test]
    fn exemple_partie1() -> io::Result<()> {
        let data = Day01::parse(EXEMPLE)?;
        let resultat = Day01::part1(&data)?;
        assert_eq!(resultat.to_string(), "186276");
        Ok(())
    }

    #[test]
    fn exemple_partie2() -> io::Result<()> {
        let data = Day01::parse(EXEMPLE)?;
        let resultat = Day01::part2(&data)?;
        assert_eq!(resultat.to_string(), "193050");
        Ok(())
    }
}
