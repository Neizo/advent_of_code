use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_advent_of_code"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn help_is_successful() {
    let result = run(&["--help"]);
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("--input"));
}

#[test]
fn invalid_arguments_and_selections_fail() {
    for (args, message) in [
        (vec![], "année manquante"),
        (vec!["--year"], "valeur manquante"),
        (vec!["--year", "abc"], "année invalide"),
        (vec!["--unknown"], "argument inconnu"),
        (vec!["--year", "2022", "--day", "1"], "année inconnue"),
        (vec!["--year", "2024", "--day", "0"], "hors plage"),
        (vec!["--year", "2024", "--day", "26"], "hors plage"),
        (vec!["--year", "2024", "--day", "12"], "non implémenté"),
        (
            vec!["--year", "2023", "--day", "6", "--part", "2"],
            "indisponible",
        ),
        (vec!["--year", "2025", "--day", "12"], "indisponible"),
        (vec!["--year", "2026", "--day", "1"], "indisponible"),
        (
            vec!["--year", "2026", "--day", "1", "--part", "1"],
            "indisponible",
        ),
        (
            vec!["--year", "2026", "--day", "1", "--part", "2"],
            "indisponible",
        ),
        (vec!["--year", "2024", "--part", "3"], "partie invalide"),
        (vec!["--year", "2024", "--input", "x"], "nécessite --day"),
        (
            vec![
                "--year",
                "2024",
                "--day",
                "1",
                "--input",
                "missing-file-for-cli-test",
            ],
            "entrée",
        ),
    ] {
        let result = run(&args);
        assert!(!result.status.success(), "{args:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(message),
            "{args:?}: {:?}",
            result.stderr
        );
    }
}

#[test]
fn explicit_input_wins_and_legacy_year_alias_works() {
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/2025-day01.txt");
    // Working directory has no default input tree. Only --input can succeed.
    let result = Command::new(env!("CARGO_BIN_EXE_advent_of_code"))
        .current_dir(std::env::temp_dir())
        .args([
            "year", "2025", "--day", "1", "--part", "2", "--input", fixture,
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = String::from_utf8_lossy(&result.stdout);
    assert!(text.contains("2025 · Jour 01"));
    assert!(text.contains("Partie 2 : 6"));
    assert!(!text.contains("Partie 1"));
}
