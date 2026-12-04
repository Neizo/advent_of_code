fn parse_input(content: &str) -> Vec<Vec<u64>> {
    content
        .lines()
        .map(|line| {
            line.chars()
                .map(|ch| ch.to_digit(10).unwrap() as u64)
                .collect()
        })
        .collect()
}

pub fn enigme1(data: &[Vec<u64>]) -> u64 {
    let bank_array = data.to_vec();
    let mut combinaison: Vec<Vec<u64>> = Vec::new();
    for bank_line in bank_array {
        let mut bank_line_combinaison: Vec<u64> = Vec::new();
        for (idx, bank) in bank_line.iter().enumerate() {
            for bank2 in &bank_line[idx + 1..bank_line.len()] {
                bank_line_combinaison
                    .push((bank.to_string() + &bank2.to_string()).parse().unwrap());
            }
        }
        combinaison.push(bank_line_combinaison);
    }

    combinaison
        .iter()
        .map(|v| *v.iter().max().unwrap())
        .collect::<Vec<u64>>()
        .iter()
        .sum::<u64>()
}

fn find_largest_joltage(digits: Vec<u64>) -> String {
    let total_len = digits.len();
    let target_len = 12;
    let to_remove = total_len - target_len;

    let mut result = digits.clone();

    // On supprime "to_remove" chiffres en choisissant toujours
    // le plus petit qui bloque un plus grand à sa droite
    for _ in 0..to_remove {
        let mut min_pos = 0;

        /* Pour maximiser le nombre final, on veut supprimer les "petits" chiffres qui bloquent des "grands" chiffres à leur droite.*/
        let mut found = false;
        for i in 0..result.len() - 1 {
            if result[i] < result[i + 1] {
                min_pos = i;
                found = true;
                break;
            }
            // Si on arrive à la fin sans trouver, on prend le dernier
            if i == result.len() - 2 {
                min_pos = result.len() - 1;
            }
        }

        // Si tous les chiffres sont en ordre décroissant, supprimer le dernier
        if found == false && result.len() > 1 {
            min_pos = result.len() - 1;
        }

        result.remove(min_pos);
    }

    result.iter().map(|d| d.to_string()).collect()
}

pub fn enigme2(data: &[Vec<u64>]) -> u64 {
    let bank_array = data.to_vec();
    let mut joltages = Vec::new();

    for bank_line in bank_array {
        joltages.push(find_largest_joltage(bank_line).parse::<u64>().unwrap());
    }

    joltages.iter().sum::<u64>()
}

pub struct Day03;
impl crate::core::puzzle::Puzzle for Day03 {
    type Parsed = Vec<Vec<u64>>;
    type Part1 = u64;
    type Part2 = u64;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(parse_input(input))
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(enigme1(data))
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(enigme2(data))
    }
}
