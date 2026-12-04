use crate::core::puzzle::Puzzle;

pub struct Day02 {}

impl Day02 {
    fn distance(position: usize, destination: usize, cycle: usize) -> usize {
        let distance = (destination + cycle - position) % cycle;

        if distance == 0 {
            cycle
        } else {
            distance
        }
    }
}

impl Puzzle for Day02 {
    type Parsed = Vec<char>;
    type Part1 = usize;
    type Part2 = usize;
    const AVAILABLE: [bool; 2] = [true, true];

    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(input.trim().chars().collect())
    }

    fn part1(input: &Self::Parsed) -> std::io::Result<Self::Part1> {
        let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
        let mut position = 0;
        let mut total = 0;

        for &color in input {
            let destination = colors.iter()
                .position(|&c| c == color)
                .expect("Couleur non trouvée");

            total += Self::distance(position, destination, colors.len());
            position = destination;
        }

        Ok(total)
    }

    fn part2(input: &Self::Parsed) -> std::io::Result<Self::Part2> {
        let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
        let mut order = colors.to_vec();
        order.reverse();
        order.rotate_right(1);
        let mut optimized = input.clone();

        optimized.sort_by_key(|c| {
            order.iter().position(|color| color == c).unwrap()
        });

        Self::part1(&optimized)
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use crate::puzzles::year2026::Day02;
    use super::*;

    // Inclure l'exemple à la compilation, depuis la racine du package.
    const EXEMPLE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/inputs/2026/examples/Day02.txt"
    ));

    // Compléter le fichier d'exemple et la réponse attendue, puis retirer #[ignore].
    #[test]
    fn exemple_partie1() -> io::Result<()> {
        let data = Day02::parse(EXEMPLE)?;
        let resultat = Day02::part1(&data)?;
        assert_eq!(resultat.to_string(), "11");
        Ok(())
    }

    #[test]
    fn exemple_partie2() -> io::Result<()> {
        let data = "roygbvroygbvroygbv".to_string().chars().collect::<Vec<_>>();
        let resultat = Day02::part2(&data)?;
        assert_eq!(resultat.to_string(), "103");
        Ok(())
    }
}