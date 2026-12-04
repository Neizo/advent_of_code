# Advent of Code en Rust

Solutions existantes de 2023, 2024 et 2025, regroupées dans un package Rust
(édition 2021). Aucune nouvelle dépendance n'a été ajoutée pour la migration.
Le dépôt ne fixe pas de version minimale de Rust ; validation réalisée avec
Rust/Cargo 1.99.1 sur Windows 64 bits.

## Exécution

Depuis la racine du dépôt :

```sh
cargo run -- --help
cargo run -- --year 2024 --day 1
cargo run -- --year 2025 --day 1 --part 2 --input tests/fixtures/2025-day01.txt
cargo run --release -- year 2023
```

`year` reste un alias de `--year`. Sans `--day`, tous les jours ayant au moins
une partie disponible sont exécutés. Par défaut, les deux parties disponibles
sont calculées ; `--part 1`, `--part 2` et `--part both` permettent la sélection.
Une sélection explicite d'une partie indisponible échoue. Le jour 12 de 2025,
entièrement incomplet, est omis lors de l'exécution annuelle.

`--input` nécessite `--day` et prime sur le chemin par défaut. Les chemins relatifs
sont résolus depuis le répertoire courant. Aucune entrée n'est téléchargée.
Les erreurs sont écrites sur stderr avec un code de sortie non nul.

| Année | Chemin par défaut |
| --- | --- |
| 2023 | `inputs/2023/day<NN>.txt` |
| 2024 | `inputs/2024/day<NN>.txt` |
| 2025 | `inputs/2025/day<NN>.txt` |

Le jour est écrit sur deux chiffres (`day01.txt`, `day12.txt`). Les anciens
chemins `inputs/aoc_*` ont été remplacés : adapter les chemins explicites
`--input` de vos scripts. Les exemples originaux de 2025 sont conservés dans
`inputs/2025/examples/day<NN>.txt` et le PDF du jour 10 dans
`inputs/2025/notes/day10-explication.pdf`. Les 46 fichiers d'entrée et annexes
ont été déplacés sans modification de contenu, vérifiée par SHA-256.

Les fichiers et leur contenu sont conservés. Le runner ne retire aucun espace
ni aucune ligne vide. Les conventions historiques restent propres aux parsers :
par exemple, 2024/5 sépare ses sections avec `---`, 2024/9 attend uniquement des
chiffres, et 2025/6 utilise les espaces et une ligne vide avant les opérateurs.

## Architecture

```text
advent_of_code/
├── Cargo.toml
├── inputs/
│   ├── 2023/day01.txt … day10.txt
│   ├── 2024/day01.txt … day11.txt
│   └── 2025/
│       ├── day01.txt … day12.txt
│       ├── examples/
│       └── notes/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── core/
│   │   ├── mod.rs
│   │   ├── puzzle.rs
│   │   └── runner.rs
│   ├── puzzles/
│   │   ├── mod.rs
│   │   ├── year2023/mod.rs, day01.rs … day10.rs
│   │   ├── year2024/mod.rs, day01.rs … day11.rs
│   │   └── year2025/mod.rs, day01.rs … day12.rs
│   ├── utils.rs
│   └── utils/
└── tests/
```

Les modules utilitaires existants restent conservés. L'année 2026 expose un
squelette de jour 1, enregistré avec ses deux parties indisponibles.

- `src/core/puzzle.rs` définit `Puzzle` : données possédées `Parsed`, réponses typées
  `Part1` et `Part2`, parsing et calculs indépendants. Les erreurs utilisent
  `std::io::Result`, déjà présent dans le projet. `AVAILABLE` décrit les parties
  réellement disponibles ; une partie absente renvoie `Unsupported`.
- `src/core/runner.rs` appelle le parser une fois, partage les données en lecture et
  mesure séparément parsing et calculs. Les réponses deviennent des chaînes
  uniquement à cette frontière commune. Les erreurs portent année, jour et étape.
- `src/puzzles/mod.rs` expose les années et contient le registre explicite de fonctions monomorphisées
  `run_puzzle::<DayXX>`. Il accepte des types associés différents sans objet
  `dyn Puzzle`, macro d'enregistrement ou dépendance supplémentaire.
- `src/main.rs` gère les arguments, la lecture des fichiers et l'affichage.
- `src/lib.rs` expose `core`, `puzzles` et les utilitaires existants.
  Les algorithmes sont dans `src/puzzles/year<année>/day<NN>.rs`.

Les anciens dispatchers annuels et fonctions combinant lecture/calcul/affichage
ont été remplacés. Pour un appel Rust, importer le type du jour et le trait :

```rust
use advent_of_code::{puzzles::year2025::day01::Day01, core::puzzle::Puzzle};

let parsed = Day01::parse("L50\nR50\n")?;
let part2 = Day01::part2(&parsed)?;
let part1 = Day01::part1(&parsed)?;
Ok::<(), std::io::Error>(())
```

Le format d'affichage est commun aux trois années : en-tête de Noël 🎄 avec
année et jour, cadeaux 🎁 pour les réponses, temps de calcul par partie,
parsing ❄️ et total ✨. Le total additionne parsing et parties exécutées,
sans la lecture du fichier ni l'affichage. `--part` affiche uniquement la partie
sélectionnée. Les durées historiques incluaient parfois la lecture et le parsing :
elles ne sont donc pas directement comparables aux nouvelles mesures.

## Inventaire et limites conservées

| Année | Modules présents | État |
| --- | --- | --- |
| 2023 | 1–10 | Deux parties, sauf jour 6 : partie 1 uniquement |
| 2024 | 1–11 | Deux sorties historiques conservées |
| 2025 | 1–12 | Deux parties pour 1–11 ; jour 12 sans solution |

Les autres jours sont absents du registre. Pour 2023/6, l'ancienne partie 2
retournait toujours `46561107` sans calcul. Cette valeur est conservée dans
`LEGACY_PART2_ANSWER`, mais n'est plus présentée comme une solution générale.
Les deux zéros TODO de 2025/12 sont remplacés par une indisponibilité explicite.

La migration ne certifie pas l'exactitude des algorithmes Advent of Code :
2024/8 renvoie le même calcul pour les deux parties, 2025/8 utilise toujours
1000 connexions même sur l'exemple, et 2025/10 conserve son solveur linéaire
avec arrondi. Ces comportements n'ont pas été corrigés silencieusement.

Les parsers historiques comportent encore des `unwrap`, des indexations et,
pour certains, l'ignorance de lignes invalides. Le runner contextualise les
panics récupérables ; le hook Rust peut aussi écrire le diagnostic initial sur
stderr. Les appels directs au trait gardent ces limites historiques. Cela ne
remplace pas une validation complète d'entrées arbitraires et ne récupère pas
un processus configuré avec `panic=abort`.

## Vérification

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets
# Facultatif : nécessite les entrées locales originales.
cargo test --release --test local_inputs -- --ignored
```

Avant migration, `cargo test --workspace` passait avec zéro test ; Clippy
signalait 131 avertissements et le formatage n'était pas conforme. Aucun
README, script CI ou fichier de version Rust n'était présent. Le seul fichier
non suivi préexistant était `AGENTS.md`, conservé sans modification.

Les 32 jours exécutables ont été comparés sur les mêmes entrées avant/après :
63 réponses calculées identiques, hors constante et TODO mentionnés ci-dessus.
Ce sont des résultats observés, pas des réponses officiellement vérifiées.

Les tests ordinaires utilisent des fixtures autonomes : les 11 exemples 2025
du dépôt et quatre petits fragments d'entrées 2023/2024. Leurs valeurs attendues
ont été obtenues avec le code antérieur à la migration. Ils couvrent également
le parsing unique, les erreurs par étape, les clés du registre, les parties
indisponibles, l'indépendance des parties, les espaces/fins de ligne et la CLI.
Les 32 tests `local_inputs` sont ignorés par défaut pour rester utilisables
sans les entrées privées ; leur commande explicite échoue si une entrée manque.

Validation finale : 24 tests autonomes et les 32 tests sur entrées locales
réussis, `cargo fmt --all -- --check` conforme, commandes CLI ci-dessus exécutées.
Clippy termine avec succès et 103 avertissements restants dans le code historique
(contre 131 initialement) ; aucune politique `-D warnings` n'existait.

## Ajouter un jour

### Squelette 2026 / jour 1

`src/puzzles/year2026/day01.rs` est prêt à compléter : adapter `Parsed` et
`parse`, implémenter chaque partie puis passer son indicateur `AVAILABLE` à
`true`. Les types de réponses provisoires sont `usize`. Le parsing provisoire
conserve simplement le texte intact.

Dans les tests du module, remplir `EXEMPLE` et les réponses attendues, puis
retirer les attributs `#[ignore]`. Adapter également les tests du squelette
(indisponibilité et conservation du texte) ainsi que les attentes du registre
et de la CLI lorsque les parties deviennent disponibles.

```sh
cargo test year2026
cargo run -- --year 2026 --day 1 --input inputs/2026/day01.txt
```

La seconde commande signale pour l'instant « partie indisponible ». Le chemin
explicite respecte le nom actuel `day01.txt` ; sans `--input`, la convention
du runner attend `inputs/2026/day01.txt`. Aucun fichier d'entrée n'est renommé.

### Procédure générale

1. Créer `src/puzzles/year<année>/day<NN>.rs` et y définir `pub struct DayXX`.
2. Implémenter `Puzzle` avec une représentation parsée adaptée et des types de
   réponses naturels. Ne pas lire de fichier dans ce module. Une partie qui
   modifie des données prépare localement son état de travail.
3. Exposer le module avec `pub mod dayNN;` dans `src/puzzles/year<année>/mod.rs`.
   Pour une nouvelle année, ajouter `pub mod yearAAAA;` dans `src/puzzles/mod.rs`.
4. Ajouter `entry::<crate::puzzles::year<année>::day<NN>::DayXX>(année, jour)`
   dans `ENTRIES` de `src/puzzles/mod.rs`, et placer l'entrée locale dans
   `inputs/<année>/day<NN>.txt`. Le chemin est résolu automatiquement pour chaque année.
5. Pour une partie absente, mettre son indicateur `AVAILABLE` à `false` et
   retourner `crate::core::puzzle::unavailable()` ; ne pas retourner une valeur fictive.
6. Ajouter des tests d'exemple appelant `parse`, `part1` et `part2` séparément,
   avec des attentes provenant d'une référence identifiée. Mettre à jour
   l'inventaire attendu dans `tests/architecture.rs`, puis lancer les vérifications.
