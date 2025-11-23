use std::{
    collections::{HashMap, HashSet},
    convert::Infallible,
    iter::once,
    str::FromStr,
};

use itertools::Itertools;
use pathfinding::matrix::Matrix;

#[derive(Debug)]
struct Puzzle {
    map: Matrix<char>,
    antennas: HashMap<char, Vec<(usize, usize)>>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map = Matrix::from_rows(s.lines().map(|l| l.chars())).unwrap();
        let mut antennas: HashMap<char, Vec<(usize, usize)>> = HashMap::new();
        map.items()
            .filter(|(_, c)| **c != '.')
            .for_each(|(pos, c)| antennas.entry(*c).or_default().push(pos));
        Ok(Puzzle { map, antennas })
    }
}

impl Puzzle {
    fn part1(&self) -> usize {
        self.antennas
            .iter()
            .flat_map(|(_, pos)| {
                pos.iter().tuple_combinations().flat_map(|(a1, a2)| {
                    let dr = a2.0 as isize - a1.0 as isize;
                    let dc = a2.1 as isize - a1.1 as isize;
                    self.map
                        .move_in_direction(*a2, (dr, dc))
                        .into_iter()
                        .chain(self.map.move_in_direction(*a1, (-dr, -dc)))
                })
            })
            .collect::<HashSet<_>>()
            .len()
    }

    fn part2(&self) -> usize {
        self.antennas
            .iter()
            .flat_map(|(_, pos)| {
                pos.iter().tuple_combinations().flat_map(|(a1, a2)| {
                    let dr = a2.0 as isize - a1.0 as isize;
                    let dc = a2.1 as isize - a1.1 as isize;
                    self.map
                        .in_direction(*a2, (dr, dc))
                        .chain(self.map.in_direction(*a1, (-dr, -dc)))
                        .chain(once(*a1))
                        .chain(once(*a2))
                })
            })
            .collect::<HashSet<_>>()
            .len()
    }
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", puzzle.part1());
    println!("Part 2 = {}", puzzle.part2());
}
