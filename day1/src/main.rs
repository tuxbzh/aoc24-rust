use std::collections::HashMap;

fn part1(puzzle: &[(usize, usize)]) -> usize {
    let mut left = puzzle.iter().map(|e| e.0).collect::<Vec<_>>();
    let mut right = puzzle.iter().map(|e| e.1).collect::<Vec<_>>();

    left.sort_unstable();
    right.sort_unstable();

    left.iter()
        .zip(right.iter())
        .map(|(l, r)| l.abs_diff(*r))
        .sum()
}

fn part2(puzzle: &[(usize, usize)]) -> usize {
    let mut right_occ: HashMap<usize, usize> = HashMap::new();

    let left = puzzle.iter().map(|e| e.0).collect::<Vec<_>>();

    puzzle
        .iter()
        .map(|e| e.1)
        .for_each(|e| *right_occ.entry(e).or_default() += 1);

    left.iter()
        .map(|l| *l * right_occ.get(l).copied().unwrap_or_default())
        .sum()
}

fn parse_input(input: &str) -> Vec<(usize, usize)> {
    input
        .lines()
        .map(|l| {
            let mut s = l.split_ascii_whitespace();
            (
                s.next().unwrap().parse::<usize>().unwrap(),
                s.next().unwrap().parse::<usize>().unwrap(),
            )
        })
        .collect::<Vec<_>>()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = parse_input(input);
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
