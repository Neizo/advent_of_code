enum PART {
    PART1,
    PART2,
}

fn parse_input(input: &str) -> Vec<(i64, Vec<i64>)> {
    input
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split(':').collect();
            let target = parts[0].trim().parse::<i64>().unwrap();
            let numbers = parts[1]
                .trim()
                .split_whitespace()
                .map(|num| num.parse::<i64>().unwrap())
                .collect();
            (target, numbers)
        })
        .collect()
}

fn compute(a: i64, b: i64, op: &str, part: &PART) -> Option<i64> {
    match op {
        "+" => Some(a + b),
        "*" => Some(a * b),
        _ => match part {
            PART::PART1 => None,
            PART::PART2 => match op {
                "||" => {
                    let digits = b.to_string();
                    let concatenated = format!("{}{}", a, digits).parse::<i64>().ok()?;
                    Some(concatenated)
                }
                &_ => None,
            },
        },
    }
}

fn can_solve(numbers: &[i64], target: i64, part: &PART) -> bool {
    // BFS pour explorer les combinaisons d'opérateurs
    let mut queue = vec![(numbers[0], 0)]; // (résultat courant, index du nombre suivant)

    while let Some((current, index)) = queue.pop() {
        if index == numbers.len() - 1 {
            if current == target {
                return true;
            }
            continue;
        }

        /*On avance chiffre par chiffre de l'équation et on remplis queue tant qu'on dépasse pas le résultat attendu, si on le dépasse on arrête de remplir et on sort du while,
         * ce qui fait gagner du temps car on ne fait pas toutes les équations à 100% on s'arrête dès qu'on sais que c'est plus valide
         */
        for &op in &["+", "*", "||"] {
            if let Some(next_result) = compute(current, numbers[index + 1], op, part) {
                if next_result <= target {
                    queue.push((next_result, index + 1));
                }
            }
        }
    }

    false
}

fn find_total_calibration(equations: &Vec<(i64, Vec<i64>)>, part: &PART) -> i64 {
    equations
        .iter()
        .filter_map(|(target, numbers)| {
            if can_solve(numbers, *target, part) {
                Some(target)
            } else {
                None
            }
        })
        .sum()
}
pub struct Day07;
impl crate::core::puzzle::Puzzle for Day07 {
    type Parsed = Vec<(i64, Vec<i64>)>;
    type Part1 = i64;
    type Part2 = i64;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(parse_input(input))
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(find_total_calibration(data, &PART::PART1))
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(find_total_calibration(data, &PART::PART2))
    }
}
