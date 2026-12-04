fn parse_input(content: &str) -> Vec<String> {
    let input = content;
    input.lines().map(|line| line.to_string()).collect()
}

pub struct Day12;
impl crate::core::puzzle::Puzzle for Day12 {
    type Parsed = Vec<String>;
    type Part1 = usize;
    type Part2 = usize;
    const AVAILABLE: [bool; 2] = [false, false];
    fn parse(input: &str) -> std::io::Result<Self::Parsed> {
        Ok(parse_input(input))
    }
    fn part1(data: &Self::Parsed) -> std::io::Result<Self::Part1> {
        let _ = data;
        crate::core::puzzle::unavailable()
    }
    fn part2(data: &Self::Parsed) -> std::io::Result<Self::Part2> {
        let _ = data;
        crate::core::puzzle::unavailable()
    }
}
