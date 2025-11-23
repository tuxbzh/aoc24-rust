use std::{convert::Infallible, str::FromStr};

use pathfinding::matrix::Matrix;
use pathfinding::prelude::{bfs, count_paths};

struct Puzzle {
    map: Matrix<u32>,
    starts: Vec<(usize, usize)>,
    ends: Vec<(usize, usize)>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map = Matrix::from_rows(
            s.lines()
                .map(|l| l.chars().map(|c| c.to_digit(10).unwrap())),
        )
        .unwrap();

        let starts = map
            .items()
            .filter(|(_, c)| **c == 0)
            .map(|(p, _)| p)
            .collect::<Vec<_>>();

        let ends = map
            .items()
            .filter(|(_, c)| **c == 9)
            .map(|(p, _)| p)
            .collect::<Vec<_>>();

        Ok(Puzzle { map, starts, ends })
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    puzzle
        .starts
        .iter()
        .map(|start| {
            puzzle
                .ends
                .iter()
                .filter(|end| {
                    bfs(
                        start,
                        |pos| {
                            puzzle
                                .map
                                .neighbours(*pos, false)
                                .filter(|p| {
                                    *puzzle.map.get(*p).unwrap()
                                        == puzzle.map.get(*pos).unwrap() + 1
                                })
                                .collect::<Vec<_>>()
                        },
                        |pos| *pos == **end,
                    )
                    .is_some()
                })
                .count()
        })
        .sum::<usize>()
}

fn part2(puzzle: &Puzzle) -> usize {
    puzzle
        .starts
        .iter()
        .map(|start| {
            puzzle
                .ends
                .iter()
                .map(|end| {
                    count_paths(
                        *start,
                        |pos| {
                            puzzle
                                .map
                                .neighbours(*pos, false)
                                .filter(|p| {
                                    *puzzle.map.get(*p).unwrap()
                                        == puzzle.map.get(*pos).unwrap() + 1
                                })
                                .collect::<Vec<_>>()
                        },
                        |pos| *pos == *end,
                    )
                })
                .sum::<usize>()
        })
        .sum::<usize>()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
