struct Node {
    parent: usize,
    size: usize,
}

pub type Junctions = (Vec<Vec<usize>>, Vec<(usize, usize, usize)>);

fn parse_input(content: &str) -> Junctions {
    let boxes: Vec<Vec<usize>> = content
        .lines()
        .map(|line| {
            line.split(",")
                .map(|x| x.parse::<usize>().unwrap())
                .collect::<Vec<usize>>()
        })
        .collect();

    let mut pairs = Vec::with_capacity(boxes.len() * (boxes.len() - 1));
    for (i, v1) in boxes.iter().enumerate() {
        for (j, v2) in boxes.iter().enumerate().skip(i + 1) {
            let dx = v1[0].abs_diff(v2[0]);
            let dy = v1[1].abs_diff(v2[1]);
            let dz = v1[2].abs_diff(v2[2]);
            let distance = dx * dx + dy * dy + dz * dz;
            pairs.push((i, j, distance));
        }
    }

    pairs.sort_unstable_by_key(|&(.., distance)| distance);

    (boxes, pairs)
}

fn find(nodes: &mut [Node], mut x: usize) -> usize {
    while nodes[x].parent != x {
        let parent = nodes[x].parent;
        (x, nodes[x].parent) = (parent, nodes[parent].parent);
    }

    x
}

fn union(nodes: &mut [Node], mut x: usize, mut y: usize) -> usize {
    x = find(nodes, x);
    y = find(nodes, y);

    if x != y {
        if nodes[x].size < nodes[y].size {
            (x, y) = (y, x);
        }

        nodes[y].parent = x;
        nodes[x].size += nodes[y].size;
    }

    nodes[x].size
}

pub fn enigme1(data: &Junctions) -> usize {
    let (boxes, pairs) = data.clone();
    let mut nodes: Vec<_> = (0..boxes.len())
        .map(|i| Node { parent: i, size: 1 })
        .collect();

    for &(i, j, ..) in pairs.iter().take(1000) {
        union(&mut nodes, i, j);
    }

    nodes.sort_unstable_by_key(|node| node.size);
    nodes.iter().rev().take(3).map(|node| node.size).product()
}

pub fn enigme2(data: &Junctions) -> usize {
    let (boxes, pairs) = data.clone();
    let mut nodes: Vec<_> = (0..boxes.len())
        .map(|i| Node { parent: i, size: 1 })
        .collect();

    for (i, j, ..) in pairs {
        if union(&mut nodes, i, j) == boxes.len() {
            return boxes[i][0] * boxes[j][0];
        }
    }

    0
}

pub struct Day08;
impl crate::core::puzzle::Puzzle for Day08 {
    type Parsed = Junctions;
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
