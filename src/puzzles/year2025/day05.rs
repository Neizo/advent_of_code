use std::ops::RangeInclusive;

fn parse_input(content: &str) -> (Vec<RangeInclusive<usize>>, Vec<usize>) {
    let ranges: Vec<RangeInclusive<usize>> = content
        .lines()
        .by_ref()
        .take_while(|line| !line.trim().is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split('-').collect();
            let start = parts[0].parse::<usize>().unwrap();
            let end = parts[1].parse::<usize>().unwrap();
            start..=end
        })
        .collect();

    let ids: Vec<usize> = content
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.contains("-"))
        .map(|line| line.trim().parse::<usize>().unwrap())
        .collect();

    (ranges, ids)
}

pub fn enigme1(data: &(Vec<RangeInclusive<usize>>, Vec<usize>)) -> usize {
    let (ranges, ids) = data.clone();

    ids.iter()
        .filter(|id| ranges.iter().any(|range| range.contains(id)))
        .count()
}

fn merge_overlaps(ranges: Vec<RangeInclusive<usize>>) -> Vec<RangeInclusive<usize>> {
    if ranges.is_empty() {
        return vec![];
    }

    // Trier les ranges par début
    let mut sorted_ranges = ranges;
    sorted_ranges.sort_by_key(|r| *r.start());

    let mut result = Vec::new();
    let mut current = sorted_ranges[0].clone();

    for next in sorted_ranges.into_iter().skip(1) {
        // Vérifier si les ranges se chevauchent ou sont adjacents
        if *current.end() >= *next.start() - 1 {
            // Fusionner : étendre current jusqu'au max des deux fins
            current = *current.start()..=(*current.end().max(next.end()));
        } else {
            // Pas de chevauchement : ajouter current et passer à next
            result.push(current);
            current = next;
        }
    }

    // Ajouter le dernier range
    result.push(current);

    result
}

pub fn enigme2(data: &(Vec<RangeInclusive<usize>>, Vec<usize>)) -> usize {
    let (ranges, _) = data.clone();
    let merged_ranges = merge_overlaps(ranges);

    merged_ranges
        .iter()
        .map(|range| range.end() - range.start() + 1)
        .collect::<Vec<usize>>()
        .iter()
        .sum::<usize>()
}

pub struct Day05;
impl crate::core::puzzle::Puzzle for Day05 {
    type Parsed = (Vec<RangeInclusive<usize>>, Vec<usize>);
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
