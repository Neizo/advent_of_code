use advent_of_code::{
    core::runner::{Part, RunOutput},
    puzzles::{self as registry, ENTRIES},
};
use std::{env, fs, path::PathBuf, process::ExitCode};

const HELP: &str = "Usage : advent_of_code --year <année> [--day <1..25>] [--part <1|2|both>] [--input <chemin>]\nSans --day : tous les jours disponibles de l'année. Alias historique : year <année>.\nLancer depuis la racine du dépôt pour les chemins d'entrée par défaut.";

fn execute() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let (mut year, mut day, mut input) = (None, None, None::<PathBuf>);
    let mut part = Part::Both;
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            println!("{HELP}");
            return Ok(());
        }
        if !matches!(
            arg.as_str(),
            "year" | "--year" | "--day" | "--part" | "--input"
        ) {
            return Err(format!("argument inconnu : {arg}\n{HELP}"));
        }
        let value = args
            .next()
            .ok_or_else(|| format!("valeur manquante pour {arg}"))?;
        match arg.as_str() {
            "year" | "--year" => year = Some(value.parse::<u16>().map_err(|_| "année invalide")?),
            "--day" => day = Some(value.parse::<u8>().map_err(|_| "jour invalide (1..=25)")?),
            "--input" => input = Some(value.into()),
            "--part" => {
                part = match value.as_str() {
                    "1" => Part::One,
                    "2" => Part::Two,
                    "both" => Part::Both,
                    _ => return Err("partie invalide : 1, 2 ou both".into()),
                }
            }
            _ => unreachable!(),
        }
    }
    let year = year.ok_or_else(|| format!("année manquante\n{HELP}"))?;
    if input.is_some() && day.is_none() {
        return Err("--input nécessite --day".into());
    }
    let entries = if let Some(day) = day {
        vec![registry::select(year, day)?]
    } else {
        if !ENTRIES.iter().any(|e| e.year == year) {
            return Err(format!("année inconnue : {year}"));
        }
        ENTRIES
            .iter()
            .filter(|e| e.year == year && e.available != [false, false])
            .collect()
    };
    for entry in entries {
        let day = entry.day;
        if entry.available == [false, false]
            || (part == Part::One && !entry.available[0])
            || (part == Part::Two && !entry.available[1])
        {
            return Err(format!("{year} jour {day} : partie indisponible"));
        }
        let path = input
            .clone()
            .unwrap_or_else(|| registry::input_path(year, day));
        let content = fs::read_to_string(&path)
            .map_err(|e| format!("{year} jour {day} — entrée {} : {e}", path.display()))?;
        let result = (entry.run)(year, day, &content, part).map_err(|e| e.to_string())?;
        display_results(year, day, &result);
    }
    Ok(())
}

fn display_results(year: u16, day: u8, result: &RunOutput) {
    println!("\n🎄 Advent of Code · {year} · Jour {day:02} 🎄");
    println!("──────────────────────────────────────────────");

    let mut total = result.parsing;
    for (index, answer) in [&result.part1, &result.part2].into_iter().enumerate() {
        if let Some(answer) = answer {
            println!("  🎁 Partie {} : {}", index + 1, answer.value);
            println!("     ⏱  Calcul : {:.2?}\n", answer.elapsed);
            total += answer.elapsed;
        }
    }

    println!("  ❄️  Parsing : {:.2?}", result.parsing);
    println!("  ✨ Total   : {total:.2?}");
    println!("──────────────────────────────────────────────");
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Erreur : {error}");
            ExitCode::FAILURE
        }
    }
}
