use std::collections::HashMap;

fn step(puzzle: &[u64]) -> Vec<u64> {
    puzzle
        .iter()
        .flat_map(|s| {
            if *s == 0 {
                vec![1]
            } else if s.to_string().len() % 2 == 0 {
                let ss = s.to_string();
                let (sl, sr) = ss.split_at(ss.len() / 2);
                vec![sl.parse::<u64>().unwrap(), sr.parse::<u64>().unwrap()]
            } else {
                vec![*s * 2024]
            }
        })
        .collect::<Vec<_>>()
}

fn step2(puzzle: HashMap<u64, u64>) -> HashMap<u64, u64> {
    let mut res = HashMap::new();

    puzzle.into_iter().for_each(|(s, n)| {
        if s == 0 {
            *res.entry(1).or_default() += n;
        } else if s.to_string().len() % 2 == 0 {
            let ss = s.to_string();
            let (sl, sr) = ss.split_at(ss.len() / 2);
            let l = sl.parse::<u64>().unwrap();
            let r = sr.parse::<u64>().unwrap();
            *res.entry(l).or_default() += n;
            *res.entry(r).or_default() += n;
        } else {
            *res.entry(s * 2024).or_default() += n;
        }
    });

    res
}

fn part1(puzzle: &[u64]) -> usize {
    let mut p = puzzle.to_owned();
    (0..25).for_each(|_| p = step(&p));
    p.len()
}

fn part2(puzzle: &[u64]) -> u64 {
    let mut p: HashMap<u64, u64> = HashMap::new();
    puzzle.iter().for_each(|s| *p.entry(*s).or_default() += 1);
    for _ in 0..75 {
        p = step2(p)
    }

    p.into_values().sum()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input
        .split_ascii_whitespace()
        .map(|s| s.parse::<u64>().unwrap())
        .collect::<Vec<_>>();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
