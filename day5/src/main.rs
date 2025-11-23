use std::{collections::HashMap, convert::Infallible, str::FromStr};

#[derive(Debug, Default)]
struct Puzzle {
    rules: HashMap<usize, Vec<usize>>,
    updates: Vec<Vec<usize>>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: Puzzle = Default::default();
        for line in s.lines() {
            if line.is_empty() {
                continue;
            }
            if line.contains('|') {
                let (l, r) = line.split_once('|').unwrap();
                res.rules
                    .entry(l.parse::<usize>().unwrap())
                    .or_default()
                    .push(r.parse::<usize>().unwrap());
                continue;
            }
            res.updates.push(
                line.split(',')
                    .map(|s| s.parse::<usize>().unwrap())
                    .collect::<Vec<_>>(),
            );
        }
        Ok(res)
    }
}

impl Puzzle {
    fn is_correct(&self, update: &[usize]) -> bool {
        update.iter().enumerate().all(|(pos, e)| {
            self.rules
                .get(e)
                .map(|afters| {
                    afters.iter().all(|a| {
                        update
                            .iter()
                            .position(|el| *el == *a)
                            .map(|apos| apos > pos)
                            .unwrap_or(true)
                    })
                })
                .unwrap_or(true)
        })
    }

    fn correct(&self, update: &[usize]) -> Vec<usize> {
        let mut res = Vec::new();
        let mut befores = update
            .iter()
            .map(|e| {
                (
                    *e,
                    self.rules
                        .iter()
                        .filter(|(a, b)| update.contains(*a) && b.contains(e))
                        .map(|(a, _)| *a)
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<HashMap<_, _>>();

        loop {
            let elem = *befores.iter().find(|(_, v)| v.is_empty()).unwrap().0;
            befores.remove(&elem);
            befores
                .iter_mut()
                .for_each(|(_, v)| v.retain(|e| *e != elem));
            res.push(elem);
            if befores.is_empty() {
                break;
            }
        }

        res
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    puzzle
        .updates
        .iter()
        .filter(|u| puzzle.is_correct(u))
        .map(|u| u.get(u.len() / 2).unwrap())
        .sum()
}

fn part2(puzzle: &Puzzle) -> usize {
    puzzle
        .updates
        .iter()
        .filter(|u| !puzzle.is_correct(u))
        .map(|u| puzzle.correct(u))
        .map(|u| u.get(u.len() / 2).copied().unwrap())
        .sum()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input.parse::<Puzzle>().unwrap();

    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
