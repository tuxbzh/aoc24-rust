fn is_safe(r: &[i32]) -> bool {
    r.windows(2)
        .fold((true, None), |(res, sign), s| {
            if !res {
                (false, None)
            } else {
                let n = s[0];
                let m = s[1];
                let diff = m - n;
                let adiff = diff.abs();
                if !(1..=3).contains(&adiff) {
                    (false, None)
                } else if let Some(sign) = sign {
                    if diff.signum() == sign {
                        (true, Some(sign))
                    } else {
                        (false, None)
                    }
                } else {
                    (true, Some(diff.signum()))
                }
            }
        })
        .0
}

fn part1(puzzle: &[Vec<i32>]) -> usize {
    puzzle.iter().filter(|r| is_safe(r)).count()
}

fn part2(puzzle: &[Vec<i32>]) -> usize {
    puzzle
        .iter()
        .filter(|r| {
            is_safe(r)
                || (0..r.len()).any(|i| {
                    let mut rn = (*r).clone();
                    rn.remove(i);
                    is_safe(&rn)
                })
        })
        .count()
}

fn parse_input(input: &str) -> Vec<Vec<i32>> {
    input
        .lines()
        .map(|l| {
            l.split_ascii_whitespace()
                .map(|e| e.parse::<i32>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = parse_input(input);
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
