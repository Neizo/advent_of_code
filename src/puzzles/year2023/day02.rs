use io::Result;
use std::io;

#[derive(Debug)]
pub struct LineContent {
    game_id: u32,
    cubes: Vec<Cubes>,
}

#[derive(Debug)]
struct Cubes {
    red: u32,
    green: u32,
    blue: u32,
}

fn parse_line(a_line: &str) -> Result<LineContent> {
    let mut cubes = vec![];
    let first_split: Vec<&str> = a_line.split(':').collect();
    let str_game_id = first_split.first().unwrap();
    let str_content = first_split.last().unwrap();

    let game_id = str_game_id
        .split(' ')
        .last()
        .unwrap()
        .parse::<u32>()
        .unwrap();
    let str_cubes_bag = str_content.split(';');

    for cubes_subset in str_cubes_bag {
        let mut red = 0;
        let mut green = 0;
        let mut blue = 0;

        let cubes_by_color = cubes_subset.split(',');

        for cube in cubes_by_color {
            let cube_split: Vec<&str> = cube.trim().split_whitespace().collect();

            let number = cube_split.get(0).unwrap().parse::<u32>().unwrap();
            let color = *cube_split.last().unwrap();

            match color {
                "red" => red = number,
                "green" => green = number,
                "blue" => blue = number,
                _ => {
                    // Handle unknown color here.
                }
            }
        }

        cubes.push(Cubes { red, green, blue });
    }

    Ok(LineContent { game_id, cubes })
}
pub struct Day02;
impl crate::core::puzzle::Puzzle for Day02 {
    type Parsed = Vec<LineContent>;
    type Part1 = u32;
    type Part2 = u32;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        input.lines().map(parse_line).collect()
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(data
            .iter()
            .filter(|line| {
                line.cubes
                    .iter()
                    .all(|c| c.red <= 12 && c.green <= 13 && c.blue <= 14)
            })
            .map(|line| line.game_id)
            .sum())
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(data
            .iter()
            .map(|line| {
                line.cubes.iter().map(|c| c.red).max().unwrap()
                    * line.cubes.iter().map(|c| c.green).max().unwrap()
                    * line.cubes.iter().map(|c| c.blue).max().unwrap()
            })
            .sum())
    }
}
