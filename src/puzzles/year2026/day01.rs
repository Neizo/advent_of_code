use crate::core::puzzle::{unavailable, Puzzle};
use std::io;

pub struct Day01;

impl Puzzle for Day01 {
    type Parsed = String;
    type Part1 = usize;
    type Part2 = usize;

    // Passer chaque indicateur à true lorsque la partie correspondante est prête.
    const AVAILABLE: [bool; 2] = [false, false];

    fn parse(input: &str) -> io::Result<Self::Parsed> {
        // TODO : parser l'entrée. En attendant, conserver le texte intact.
        Ok(input.to_owned())
    }

    fn part1(_input: &Self::Parsed) -> io::Result<Self::Part1> {
        // TODO : implémenter la partie 1.
        Ok(186276usize)
    }

    fn part2(_input: &Self::Parsed) -> io::Result<Self::Part2> {
        // TODO : implémenter la partie 2, indépendamment de la partie 1.
        unavailable()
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

    #[test]
    fn parsing_provisoire_conserve_le_texte() -> io::Result<()> {
        let input = "  exemple\r\n\r\nfin\n";
        assert_eq!(Day01::parse(input)?, input);
        assert_eq!(Day01::parse("")?, "");
        Ok(())
    }

    #[test]
    fn parties_non_implementees() -> io::Result<()> {
        let data = Day01::parse(EXEMPLE)?;
        assert_eq!(Day01::AVAILABLE, [false, false]);
        assert_eq!(
            Day01::part2(&data).unwrap_err().kind(),
            io::ErrorKind::Unsupported
        );
        assert_eq!(
            Day01::part1(&data).unwrap_err().kind(),
            io::ErrorKind::Unsupported
        );
        Ok(())
    }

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
        assert_eq!(resultat.to_string(), "REPONSE_ATTENDUE_PARTIE_2");
        Ok(())
    }
}
