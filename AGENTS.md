# Instructions Codex — Refactorisation Advent of Code en Rust

## Contexte et objectif

Le projet existant contient des solutions Advent of Code pour 2023, 2024 et 2025. Refactoriser son architecture pour séparer le parsing, les deux parties de chaque puzzle et leur exécution, tout en conservant les résultats, les données et les conventions utiles du dépôt.

Ce fichier a été préparé sans accès au dépôt. Les chemins, commandes et signatures proposés ci-dessous sont des recommandations à adapter après audit ; ils ne décrivent pas une structure vérifiée. Ne pas inventer de solutions, de résultats attendus ou de conventions supposées.

Une fois ce fichier placé à la racine du dépôt, mener la refactorisation jusqu'à validation. Prendre les décisions courantes de manière autonome et les expliquer brièvement. Demander une clarification uniquement lorsqu'une ambiguïté bloque réellement le travail, implique une perte de données ou un changement fonctionnel non autorisé.

## 1. Auditer avant de modifier

- Lire les instructions applicables, le README, les manifestes Cargo, la configuration Rust, les commandes de CI et les éventuels scripts d'exécution.
- Examiner l'état Git et préserver les modifications de l'utilisateur. Ne pas réinitialiser, écraser ou supprimer des travaux existants.
- Identifier si le dépôt est un package ou un workspace, les éditions Rust, la version minimale supportée, les dépendances et les conventions de gestion des erreurs.
- Inventorier les années et jours réellement présents, les fonctions des deux parties, les parsers, les entrées, les exemples et les tests. Distinguer les jours complets, incomplets et absents.
- Repérer les chemins d'entrée, formats de sortie, options de lancement et interfaces déjà utilisés. Préserver leur compatibilité lorsque possible ; documenter toute adaptation nécessaire.
- Exécuter les vérifications existantes avant modification. Noter les échecs préexistants afin de les distinguer des régressions.
- Présenter un plan court fondé sur cet audit, puis poursuivre sans attendre une approbation pour les opérations ordinaires et réversibles.

## 2. Architecture cible

### Trait commun et parsing propre à chaque jour

Représenter un jour par un type Rust, par exemple `Day01`. Utiliser un trait `Puzzle` avec un type associé pour les données parsées et une fonction pour chaque partie. Éviter de transposer une hiérarchie de classes : un trait et des modules suffisent.

Voici un contrat indicatif, à adapter aux types d'erreur et aux conventions existantes :

```rust
use std::fmt::Display;

pub trait Puzzle {
    type Parsed;
    type Part1: Display;
    type Part2: Display;
    type Error: std::error::Error + Send + Sync + 'static;

    fn parse(input: &str) -> Result<Self::Parsed, Self::Error>;
    fn part1(input: &Self::Parsed) -> Result<Self::Part1, Self::Error>;
    fn part2(input: &Self::Parsed) -> Result<Self::Part2, Self::Error>;
}
```

- Garder le parsing dans le module du jour et employer une représentation adaptée au puzzle.
- Préférer des données parsées possédées pour simplifier les durées de vie. Si le projet dépend déjà de parsers empruntant l'entrée, examiner une adaptation avec types associés génériques plutôt que forcer une réécriture coûteuse.
- Conserver les types naturels des réponses, éventuellement différents entre les parties. Les convertir en texte uniquement à la frontière d'affichage ou d'effacement des types.
- Les parties doivent être appelables et testables séparément. La partie 2 ne doit pas dépendre d'un appel préalable à la partie 1 ni d'un état global mutable.
- Partager les calculs utiles avec des fonctions internes. Ne pas imposer `Clone` à tous les parsers : une partie qui doit modifier des données peut préparer localement son état de travail.
- Adapter la signature d'erreur à l'écosystème existant. Ne pas ajouter une dépendance uniquement pour reproduire cet exemple.

### Runner générique

Créer une fonction générique du type `run_puzzle<P: Puzzle>` qui :

1. Reçoit le contenu de l'entrée et, si nécessaire, les options d'exécution existantes.
2. Appelle `P::parse` une seule fois lorsqu'elle exécute les deux parties.
3. Appelle les parties sur les données parsées partagées en lecture.
4. Produit un résultat commun contenant les réponses, sans confondre une erreur avec une réponse valide.
5. Ajoute un contexte utile aux erreurs : année, jour et étape concernée.

Séparer autant que possible la lecture des fichiers, le calcul et l'affichage. Conserver les mesures de temps si elles existent, sans faire dépendre les tests de leurs valeurs.

### Registre hétérogène compatible avec les types associés

Les jours possèdent des types `Parsed`, `Part1`, `Part2` et éventuellement `Error` différents. Ne pas tenter de les stocker dans un simple `Vec<Box<dyn Puzzle>>` : le trait proposé n'est pas utilisable ainsi comme objet de trait.

Choisir la solution la plus simple adaptée au dépôt :

- **Choix par défaut : fonctions monomorphisées.** Chaque entrée du registre associe `(année, jour)` à un pointeur de fonction de signature commune. Un adaptateur générique appelle `run_puzzle::<DayXX>`, convertit les réponses en chaînes et ramène les erreurs au type commun. Enregistrer cet adaptateur spécialisé pour chaque jour.
- **Alternative : adaptateur compatible avec `dyn` (object-safe).** Définir un second trait sans méthodes génériques ni types associés non fixés, avec une méthode telle que `run(&self, input: &str) -> Result<RunOutput, RunError>`. Un wrapper générique autour d'un type `Puzzle` implémente cet adaptateur. Stocker les wrappers via le second trait, et non via `dyn Puzzle`.

Le registre doit avoir des clés uniques et permettre de sélectionner un jour sans logique métier dans la CLI. Préférer un registre explicite, un tableau ou un `match` simple ; éviter découverte dynamique, macros complexes et dépendances d'auto-enregistrement sans besoin avéré.

Ne pas enregistrer un jour absent comme s'il était implémenté. Pour les jours incomplets, préserver les parties disponibles et représenter explicitement l'indisponibilité des autres. Adapter le contrat ou l'enregistrement au besoin sans retourner de fausses réponses comme `0`.

### Organisation indicative

Si aucune convention existante ne s'y oppose, utiliser une structure proche de :

```text
src/
  main.rs             # CLI, erreurs et affichage
  lib.rs              # exposition du cœur si utile aux tests
  puzzle.rs           # contrat commun
  runner.rs           # exécution générique
  registry.rs         # correspondance année / jour / exécuteur
  years/
    mod.rs
    y2023/
      mod.rs
      day01.rs
    y2024/
      mod.rs
    y2025/
      mod.rs
```

Ce plan n'impose ni la création de tous ces fichiers ni un regroupement du workspace. Conserver les noms et frontières existants lorsqu'ils remplissent déjà ces rôles. Ne pas créer de modules vides pour les jours absents.

## 3. CLI et entrées

- Permettre de choisir explicitement une année et un jour. Préserver la syntaxe existante ; en l'absence de CLI établie, adopter une forme simple telle que `cargo run -- --year 2024 --day 1`.
- Exécuter par défaut les deux parties disponibles, sauf convention existante différente. Conserver une sélection de partie si elle existe déjà.
- Valider les arguments et distinguer un jour hors plage `1..=25`, une année inconnue, un jour non implémenté, une partie indisponible et un fichier d'entrée absent.
- Fournir une aide concise, des erreurs lisibles sur la sortie d'erreur et un code de sortie non nul en cas d'échec.
- Réutiliser la bibliothèque CLI déjà présente. Sinon, évaluer si la bibliothèque standard suffit avant d'ajouter une dépendance.
- Préserver les fichiers d'entrée, leur contenu, leur encodage et leur organisation. Centraliser la résolution des chemins et préciser le répertoire depuis lequel lancer les commandes.
- Si un chemin explicite est supporté, par exemple `--input <chemin>`, lui donner priorité sur le chemin par défaut et tester cette règle.
- Ne pas appliquer globalement `trim()` ou supprimer les lignes vides : ces caractères peuvent être significatifs. Préserver la sémantique du parsing de chaque jour, y compris les fins de ligne.
- Ne pas télécharger d'entrées, utiliser de cookie de session, ajouter de secrets ou publier les données privées. Ne pas modifier les règles d'exclusion Git sans raison liée à la migration.

## 4. Migration progressive sans changement de résultats

1. Établir une référence avant refactorisation à partir des tests, exemples et résultats connus. Si des entrées locales sont disponibles, comparer l'ancien et le nouveau calcul sur les mêmes données. Ne pas présenter ces résultats observés comme des réponses officiellement vérifiées.
2. Introduire le contrat, le runner et le registre avec un impact minimal sur les solutions existantes.
3. Migrer un premier jour représentatif et vérifier ses deux parties, son parsing et son lancement via la CLI.
4. Migrer ensuite par petits groupes cohérents, en couvrant progressivement 2023, 2024 et 2025. Vérifier chaque groupe avant de poursuivre.
5. Préserver les algorithmes et les types numériques autant que possible. Reporter les optimisations et réécritures sans rapport avec l'architecture.
6. Utiliser temporairement des adaptateurs autour du code existant si cela facilite une migration vérifiable.
7. Retirer les anciens chemins d'exécution seulement après migration de leurs usages et comparaison des résultats. Ne supprimer aucune solution ni donnée pour faire passer les tests.
8. Mettre à jour le README avec les commandes réelles, les chemins d'entrée et la procédure d'ajout d'un jour.

Si un résultat change, traiter cela comme une régression jusqu'à explication. Une correction de bug préexistant doit être identifiée séparément, étayée par un test et ne pas être glissée silencieusement dans la refactorisation.

## 5. Tests et vérifications

Réutiliser les tests existants et ajouter des tests utiles aux risques de migration :

- Exemples connus pour les deux parties des jours migrés, avec résultats attendus provenant des ressources du dépôt.
- Parsing des cas significatifs de chaque puzzle ; erreurs d'entrée mal formée lorsque le contrat les prévoit.
- Conservation des résultats de référence disponibles sur les entrées réelles, sans rendre les tests publics dépendants de fichiers privés absents.
- Runner : parsing unique pour une exécution des deux parties et propagation des erreurs.
- Registre : unicité des clés, accès aux jours présents et rejet des jours absents.
- CLI : sélection année/jour, arguments invalides, entrée absente et chemin explicite si disponible.

Adapter les commandes à la structure réelle et à la CI. Pour un workspace ordinaire, partir de :

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets
```

Respecter les options et fonctionnalités requises par le dépôt. Utiliser `-- -D warnings` si c'est sa politique ou si la base est déjà sans avertissements ; ne pas masquer les nouveaux avertissements. Ne pas activer aveuglément `--all-features` si des fonctionnalités sont incompatibles ou nécessitent des services externes.

Exécuter également les commandes CLI représentatives documentées. Ne pas annoncer une vérification réussie si elle n'a pas été exécutée. Signaler précisément les blocages liés aux outils, dépendances, entrées absentes ou échecs préexistants.

## 6. Contraintes de réalisation

- Limiter les changements à l'architecture, à la migration nécessaire, aux tests associés et à la documentation.
- Ne pas ajouter de dépendance sans bénéfice concret ; réutiliser les composants existants et respecter la version Rust supportée.
- Ne pas renommer massivement les symboles ni reformater des fichiers sans rapport, sauf effet nécessaire des règles de formatage du dépôt.
- Ne pas introduire d'`unsafe`, d'état global mutable ou de mécanisme de plugin pour ce besoin.
- Ne pas remplacer un résultat manquant par une valeur fictive ni ignorer une erreur pour obtenir un succès apparent.
- Ne pas effectuer de commit, de push ou de publication sauf demande explicite.

## 7. Critères d'acceptation

- [ ] L'audit identifie la structure réelle, les jours présents et les limites de vérification.
- [ ] Tous les jours existants des années 2023, 2024 et 2025 sont pris en charge par l'architecture commune, avec leur état d'implémentation préservé.
- [ ] Chaque jour définit son parsing et ses fonctions de parties, accessibles séparément aux tests.
- [ ] Le runner partage les données parsées et n'effectue qu'un parsing lorsqu'il exécute les deux parties.
- [ ] Le registre accepte des jours aux types associés différents sans usage invalide de `dyn Puzzle`.
- [ ] La CLI sélectionne année et jour et explique les erreurs de sélection ou d'entrée.
- [ ] Les résultats de référence disponibles sont inchangés ; aucune entrée ni solution existante n'a été perdue.
- [ ] Les tests couvrent les risques de migration et restent utilisables sans les données privées absentes.
- [ ] Le formatage, les tests et Clippy passent selon les règles du dépôt, ou les blocages préexistants et externes sont explicitement documentés.
- [ ] Aucun ajout de dépendance inutile ni changement algorithmique non justifié n'a été introduit.
- [ ] Le README explique comment exécuter un puzzle et ajouter un jour : module, implémentation du trait, enregistrement et tests.

## 8. Compte rendu final attendu

Fournir un bilan concis en français : architecture retenue et raison du choix de registre, fichiers principaux modifiés, jours migrés, exemples de commandes réellement utilisables, vérifications exécutées et résultats. Mentionner les données ou jours non vérifiables et les éventuels blocages restants. Ne déclarer la migration terminée que si tous les éléments applicables sont traités.
