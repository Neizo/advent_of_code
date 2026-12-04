


impl Puzzle for Day01 {

}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1\n2\n3\n4";

    #[test]
    fn test_part1() {
        assert_eq!(Day01.part1(EXAMPLE), "10");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day01.part2(EXAMPLE), "24");
    }
}