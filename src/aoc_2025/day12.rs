use crate::utils::utils_files::{afficher_resultats, mesurer};

const FILE_PATH_TEST: &str = "./inputs/aoc_2025/day12/inputs_test.txt";
const FILE_PATH_E1: &str = "./inputs/aoc_2025/day12/inputs_e1.txt";

fn parse_input(_file_path: &str) -> Vec<String> {
    let input = std::fs::read_to_string(_file_path).expect("Failed to read file");
    input.lines().map(|line| line.to_string()).collect()
}

pub fn get_response() {
    let (enigme1_result, time_e1) = mesurer(enigme1);
    let (enigme2_result, time_e2) = mesurer(enigme2);

    afficher_resultats(12, enigme1_result, time_e1, enigme2_result, time_e2);
}

pub fn enigme1() -> usize {
    let _data = parse_input(FILE_PATH_E1);

    // TODO: Implémenter la solution de l'énigme 1
    0
}

pub fn enigme2() -> usize {
    let _data = parse_input(FILE_PATH_E1);

    // TODO: Implémenter la solution de l'énigme 2
    0
}
