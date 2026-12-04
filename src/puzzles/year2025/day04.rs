fn parse_input(content: &str) -> Vec<Vec<char>> {
    content
        .lines()
        .map(|line| line.chars().map(|ch| ch).collect())
        .collect()
}

fn trouve_rouleau_isoler(grid: &mut Vec<Vec<char>>, replace: bool) -> Vec<(usize, usize)> {
    let mut isolated = Vec::new();
    let directions: [(i8, i8); 8] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];
    let initial_grid = grid.clone();

    for i in 0..initial_grid.len() {
        for j in 0..initial_grid[i].len() {
            if initial_grid[i][j] != '@' {
                continue;
            }
            let mut neighbor_count = 0;
            for (x, y) in directions {
                let (ni, nj) = (i as i32 + x as i32, j as i32 + y as i32);
                if ni < 0 || nj < 0 {
                    continue;
                }
                if ni >= initial_grid.len() as i32 || nj >= initial_grid[i].len() as i32 {
                    continue;
                }
                if initial_grid[ni as usize][nj as usize] == '@' {
                    neighbor_count += 1;
                    if neighbor_count >= 4 {
                        break;
                    }
                }
            }

            if neighbor_count < 4 {
                grid[i][j] = 'x';
                isolated.push((i, j));
            }
        }
    }

    if isolated.len() > 0 && replace == true {
        isolated.append(&mut trouve_rouleau_isoler(grid, replace));
    }

    isolated
}

pub fn enigme1(data: &[Vec<char>]) -> usize {
    let mut grid = data.to_vec();
    trouve_rouleau_isoler(&mut grid, false).len()
}

pub fn enigme2(data: &[Vec<char>]) -> usize {
    let mut grid = data.to_vec();
    trouve_rouleau_isoler(&mut grid, true).len()
}
pub struct Day04;
impl crate::core::puzzle::Puzzle for Day04 {
    type Parsed = Vec<Vec<char>>;
    type Part1 = usize;
    type Part2 = usize;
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
