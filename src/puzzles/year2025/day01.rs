fn parse_input(content: &str) -> Vec<(char, i64)> {
    content
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let direction = line.chars().next().unwrap();
            let distance: i64 = line[1..].parse().ok()?;
            Some((direction, distance))
        })
        .collect()
}

pub fn enigme1(data: &[(char, i64)]) -> i64 {
    let moves = data.to_vec();
    let mut dial = 50i64;
    let mut compteur = 0i64;

    for (direction, nb_move) in moves {
        let step_direction = if direction == 'L' { -1 } else { 1 };
        dial = (dial + step_direction * nb_move).rem_euclid(100);
        if dial == 0 {
            compteur += 1
        }
    }

    compteur
}

fn count_zero_crossings(start: i64, direction: char, steps: i64) -> i64 {
    let mut count = 0;
    let mut current = start;

    // Déterminer la direction de rotation
    let step_direction = if direction == 'L' { -1 } else { 1 };

    // Pour chaque pas de la rotation
    for _ in 0..steps {
        current = (current + step_direction).rem_euclid(100);
        if current == 0 {
            count += 1;
        }
    }

    count
}

pub fn enigme2(data: &[(char, i64)]) -> i32 {
    let moves = data.to_vec();
    let mut dial = 50i64;
    let mut compteur = 0i64;

    for (direction, nb_move) in moves {
        compteur += count_zero_crossings(dial, direction, nb_move);
        let step_direction = if direction == 'L' { -1 } else { 1 };
        dial = (dial + step_direction * nb_move).rem_euclid(100);
    }

    compteur as i32
}

pub struct Day01;
impl crate::core::puzzle::Puzzle for Day01 {
    type Parsed = Vec<(char, i64)>;
    type Part1 = i64;
    type Part2 = i32;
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
