use std::{convert::Infallible, str::FromStr};

#[derive(Debug)]
struct Puzzle {
    locks: Vec<(usize, usize, usize, usize, usize)>,
    keys: Vec<(usize, usize, usize, usize, usize)>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut locks = Vec::new();
        let mut keys = Vec::new();

        for item in s.split("\n\n") {
            let mut lines = item.lines();
            let first_line = lines.next().unwrap();
            if first_line.starts_with('#') {
                // Lock
                let mut res = (0, 0, 0, 0, 0);
                for l in lines {
                    let mut c = l.chars();
                    if c.next().unwrap() == '#' {
                        res.0 += 1;
                    }
                    if c.next().unwrap() == '#' {
                        res.1 += 1;
                    }
                    if c.next().unwrap() == '#' {
                        res.2 += 1;
                    }
                    if c.next().unwrap() == '#' {
                        res.3 += 1;
                    }
                    if c.next().unwrap() == '#' {
                        res.4 += 1;
                    }
                }
                locks.push(res);
            } else {
                // Key
                let mut res = (0, 0, 0, 0, 0);

                for l in lines {
                    let mut c = l.chars();
                    if c.next().unwrap() == '#' {
                        res.0 += 1;
                    }
                    if c.next().unwrap() == '#' {
                        res.1 += 1;
                    }
                    if c.next().unwrap() == '#' {
                        res.2 += 1;
                    }
                    if c.next().unwrap() == '#' {
                        res.3 += 1;
                    }
                    if c.next().unwrap() == '#' {
                        res.4 += 1;
                    }
                }
                res.0 -= 1;
                res.1 -= 1;
                res.2 -= 1;
                res.3 -= 1;
                res.4 -= 1;
                keys.push(res);
            }
        }
        Ok(Puzzle { locks, keys })
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    let mut res = 0;
    for k in &puzzle.keys {
        for l in &puzzle.locks {
            if (k.0 + l.0 <= 5)
                && (k.1 + l.1 <= 5)
                && (k.2 + l.2 <= 5)
                && (k.3 + l.3 <= 5)
                && (k.4 + l.4 <= 5)
            {
                res += 1;
            }
        }
    }
    res
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
}
