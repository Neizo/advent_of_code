use std::num::ParseIntError;

fn is_digit(
    engine_schematic: &[Vec<char>],
    index_x: usize,
    index_y: usize,
    offset_x: i32,
    offset_y: i32,
) -> bool {
    let index_y_lcl = index_y as i32 + offset_y as i32;
    let index_x_lcl = index_x as i32 + offset_x as i32;

    if index_y_lcl < 0
        || index_x_lcl < 0
        || index_y_lcl >= engine_schematic.len() as i32
        || index_x_lcl >= engine_schematic[index_y_lcl as usize].len() as i32
    {
        return false;
    };

    engine_schematic[index_y_lcl as usize][index_x_lcl as usize]
        .to_digit(10)
        .is_some()
}

fn is_symbol(element: &char) -> bool {
    element.is_ascii_punctuation() && *element != '.'
}

fn find_arround(
    engine_schematic: &[Vec<char>],
    index_x: usize,
    index_y: usize,
) -> Result<Vec<u32>, ParseIntError> {
    let mut numbers = vec![];
    let mut finded;

    for cpt_y in -1i32..=1 {
        finded = false;
        for cpt_x in -1i32..=1 {
            let is_digit = is_digit(&engine_schematic, index_x, index_y, cpt_x, cpt_y);
            if finded == false && is_digit {
                numbers.push(read_number(
                    &engine_schematic[(index_y as i32 + cpt_y) as usize],
                    index_x as i32 + cpt_x,
                )?);
                finded = true;
            } else if is_digit == false {
                finded = false;
            }
        }
    }

    Ok(numbers)
}

fn read_number(line_engine_schematic: &Vec<char>, index_x: i32) -> Result<u32, ParseIntError> {
    let (mut read_right, mut read_left) = (true, true);
    let (mut index_x1, mut index_x2) = (index_x, index_x);

    while read_right || read_left {
        if index_x1 - 1 < 0 {
            read_left = false
        }
        if index_x2 == (line_engine_schematic.len()) as i32 {
            read_right = false
        }

        if read_left
            && line_engine_schematic[(index_x1 - 1) as usize]
                .to_digit(10)
                .is_some()
        {
            index_x1 -= 1
        } else {
            read_left = false
        }
        if read_right
            && line_engine_schematic[index_x2 as usize]
                .to_digit(10)
                .is_some()
        {
            index_x2 += 1
        } else {
            read_right = false
        }
    }

    line_engine_schematic[(index_x1 as usize)..(index_x2 as usize)]
        .into_iter()
        .collect::<String>()
        .parse::<u32>()
}

fn adjacent_numbers(grid: &[Vec<char>]) -> Vec<(char, Vec<u32>)> {
    let mut result = Vec::new();
    for (y, line) in grid.iter().enumerate() {
        for (x, element) in line.iter().enumerate() {
            if is_symbol(element) {
                if let Ok(numbers) = find_arround(grid, x, y) {
                    result.push((*element, numbers));
                }
            }
        }
    }
    result
}

pub struct Day03;
impl crate::core::puzzle::Puzzle for Day03 {
    type Parsed = Vec<Vec<char>>;
    type Part1 = u32;
    type Part2 = u32;
    const AVAILABLE: [bool; 2] = [true, true];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(input.lines().map(|line| line.chars().collect()).collect())
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        Ok(adjacent_numbers(data)
            .iter()
            .map(|(_, numbers)| numbers.iter().sum::<u32>())
            .sum())
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        Ok(adjacent_numbers(data)
            .iter()
            .filter(|(symbol, numbers)| *symbol == '*' && numbers.len() == 2)
            .map(|(_, numbers)| numbers.iter().product::<u32>())
            .sum())
    }
}
