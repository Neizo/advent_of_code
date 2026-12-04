use std::collections::HashSet;
use crate::core::puzzle::Puzzle;

pub struct Day03 {}

impl Day03 {

}

impl Puzzle for Day03 {
    type Parsed = Vec<Vec<char>>;
    type Part1 = usize;
    type Part2 = usize;
    const AVAILABLE: [bool; 2] = [true, true];

    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(input.lines()
            .map(|line| line.chars().collect())
            .collect())
    }

    fn part1(input: &Self::Parsed) -> std::io::Result<Self::Part1> {
        let height = input.len();
        let width = input[0].len();
        let mut total = 0;

        for y in 0..height {
            for x in 0..width {
                if input[y][x] != '#' {
                    continue;
                }

                let max_size = (width - 1 - x).min(height - 1 - y);

                for d in 1..=max_size {
                    if input[y][x + d] == '#'
                        && input[y + d][x] == '#'
                        && input[y + d][x + d] == '#'
                    {
                        total += 1;
                    }
                }
            }
        }

        Ok(total)
    }

    fn part2(input: &Self::Parsed) -> std::io::Result<Self::Part2> {
        let mut trees = HashSet::new();

        // Récupération des coordonnées des arbres
        for (y, row) in input.iter().enumerate() {
            for (x, &cell) in row.iter().enumerate() {
                if cell == '#' {
                    trees.insert((x as i32, y as i32));
                }
            }
        }

        let mut total = 0;

        // Parcours de chaque couple d'arbres
        for &(ax, ay) in &trees {
            for &(bx, by) in &trees {
                if (ax, ay) == (bx, by) {
                    continue;
                }

                let dx = bx - ax;
                let dy = by - ay;

                // Calcul des deux autres sommets
                let c = (bx - dy, by + dx);
                let d = (ax - dy, ay + dx);

                if trees.contains(&c) && trees.contains(&d) {
                    total += 1;
                }
            }
        }

        // Chaque carré est détecté quatre fois
        Ok(total / 4)
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use super::*;

    // Inclure l'exemple à la compilation, depuis la racine du package.
    const EXEMPLE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/inputs/2026/examples/Day03.txt"
    ));

    // Compléter le fichier d'exemple et la réponse attendue, puis retirer #[ignore].
    #[test]
    fn exemple_partie1() -> io::Result<()> {
        let data = Day03::parse(EXEMPLE)?;
        let resultat = Day03::part1(&data)?;
        assert_eq!(resultat.to_string(), "30");
        Ok(())
    }

    #[test]
    fn exemple_partie2() -> io::Result<()> {
        let data = Day03::parse(EXEMPLE)?;
        let resultat = Day03::part2(&data)?;
        assert_eq!(resultat.to_string(), "50");
        Ok(())
    }
}