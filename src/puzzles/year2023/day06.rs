use std::str::Lines;

#[derive(Debug)]
pub struct Races {
    time: u64,
    distance: u64,
}

fn parse_file(lines: Lines) -> Vec<Races> {
    let mut data = vec![];
    let mut races = vec![];

    for line in lines {
        data.push(
            extract_value(line)
                .iter()
                .map(|str_value| str_value.parse::<u64>().unwrap())
                .collect::<Vec<u64>>(),
        )
    }

    for indx in 0..data[0].len() {
        races.push(Races {
            time: data[0][indx],
            distance: data[1][indx],
        })
    }

    races
}

fn extract_value(line: &str) -> Vec<&str> {
    let str_value: Vec<&str> = line
        .split(":")
        .last()
        .unwrap()
        .trim()
        .split_whitespace()
        .collect();

    str_value
}

fn part_1(races: &Vec<Races>) -> u64 {
    let simulation: Vec<u64> = races
        .iter()
        .map(|race| {
            (0..=race.time)
                .map(|time_holding| (race.time - time_holding) * time_holding)
                .collect::<Vec<u64>>()
                .iter()
                .fold(0u64, |nb_winning, distance_simulation| {
                    if distance_simulation > &race.distance {
                        nb_winning + 1
                    } else {
                        nb_winning
                    }
                })
        })
        .collect::<Vec<_>>();

    simulation.iter().fold(1, |value, simu| value * simu)
}

/// Historical hard-coded answer; no general part 2 algorithm existed.
pub const LEGACY_PART2_ANSWER: u64 = 46_561_107;

pub struct Day06;
impl crate::core::puzzle::Puzzle for Day06 {
    type Parsed = Vec<Races>;
    type Part1 = u64;
    type Part2 = u64;
    const AVAILABLE: [bool; 2] = [true, false];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(parse_file(input.lines()))
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(part_1(data))
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        let _ = data;
        crate::core::puzzle::unavailable()
    }
}
