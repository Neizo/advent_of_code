use std::collections::HashMap;

fn parse_file(input: &str) -> Result<(Vec<i64>, Vec<i64>), std::io::Error> {
    let (mut left_numbers, mut right_numbers) = (Vec::new(), Vec::new());

    input
        .lines()
        .map(|line| line.trim().split_whitespace().collect::<Vec<&str>>())
        .for_each(|values| {
            if let (Ok(left), Ok(right)) = (values[0].parse::<i64>(), values[1].parse::<i64>()) {
                left_numbers.push(left);
                right_numbers.push(right);
            }
        });

    Ok((left_numbers, right_numbers))
}

fn enigme1(left_numbers: &Vec<i64>, right_numbers: &Vec<i64>) -> i64 {
    left_numbers
        .iter()
        .zip(right_numbers.iter()) // Parcourt les deux vecteurs en parallèle
        .map(|(left, right)| (left - right).abs()) // Calcule la distance absolue pour chaque paire
        .sum() // Somme toutes les distances
}

fn enigme2(left_numbers: &Vec<i64>, right_numbers: &Vec<i64>) -> i64 {
    let mut occurrences = HashMap::new();
    for &number in right_numbers {
        *occurrences.entry(number).or_insert(0) += 1;
    }

    // Calculer le score de similarité
    left_numbers
        .iter()
        .map(|&left_number| {
            let count = occurrences.get(&left_number).copied().unwrap_or(0);
            left_number * count
        })
        .sum()
}
pub struct Day01;
impl crate::core::puzzle::Puzzle for Day01 {
    type Parsed = (Vec<i64>, Vec<i64>);
    type Part1 = i64;
    type Part2 = i64;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        let (mut a, mut b) = parse_file(input)?;
        a.sort();
        b.sort();
        Ok((a, b))
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(enigme1(&data.0, &data.1))
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(enigme2(&data.0, &data.1))
    }
}
