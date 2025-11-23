fn eval(values: &[u64], ops: u64) -> u64 {
    values.iter().enumerate().fold(0, |acc, (pos, v)| {
        if pos == 0 {
            *v
        } else {
            let op = ops & (1 << (pos - 1));
            if op == 0 {
                acc + *v
            } else {
                acc * *v
            }
        }
    })
}

fn eval2(values: &[u64], ops: u64) -> u64 {
    values.iter().enumerate().fold(0, |acc, (pos, v)| {
        if pos == 0 {
            *v
        } else {
            let op = (ops / (3u64.pow(pos as u32 - 1))) % 3;
            if op == 0 {
                acc + *v
            } else if op == 1 {
                acc * *v
            } else {
                acc * 10u64.pow(v.ilog10() + 1) + *v
            }
        }
    })
}

fn part1(puzzle: &[(u64, Vec<u64>)]) -> u64 {
    puzzle
        .iter()
        .filter(|(res, values)| {
            (0..2u64.pow(values.len() as u32 - 1)).any(|ops| eval(values, ops) == *res)
        })
        .map(|(res, _)| *res)
        .sum()
}

fn part2(puzzle: &[(u64, Vec<u64>)]) -> u64 {
    puzzle
        .iter()
        .filter(|(res, values)| {
            (0..3u64.pow(values.len() as u32 - 1)).any(|ops| eval2(values, ops) == *res)
        })
        .map(|(res, _)| *res)
        .sum()
}

fn parse_input(input: &str) -> Vec<(u64, Vec<u64>)> {
    input
        .lines()
        .map(|l| l.split_once(": ").unwrap())
        .map(|(l, r)| {
            (
                l.parse::<u64>().unwrap(),
                r.split_ascii_whitespace()
                    .map(|e| e.parse::<u64>().unwrap())
                    .collect::<Vec<_>>(),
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
