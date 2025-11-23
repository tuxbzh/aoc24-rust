use std::{collections::HashMap, collections::HashSet, convert::Infallible, str::FromStr};

use pathfinding::{
    matrix::Matrix,
    prelude::{dijkstra, dijkstra_all},
};

#[derive(Debug)]
struct Puzzle {
    map: Matrix<char>,
    start: (usize, usize),
    end: (usize, usize),
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = Matrix::from_rows(s.lines().map(|l| l.chars())).unwrap();
        let start = map
            .items()
            .filter_map(|(p, c)| (*c == 'S').then_some(p))
            .next()
            .unwrap();
        let end = map
            .items()
            .filter_map(|(p, c)| (*c == 'E').then_some(p))
            .next()
            .unwrap();
        *map.get_mut(start).unwrap() = '.';
        *map.get_mut(end).unwrap() = '.';

        Ok(Puzzle { map, start, end })
    }
}

impl Puzzle {
    fn successors(
        &self,
        pos: (usize, usize),
        dir: (isize, isize),
    ) -> Vec<(((usize, usize), (isize, isize)), usize)> {
        let mut next = Vec::new();
        if let Some(next_pos) = self.map.move_in_direction(pos, dir) {
            if *self.map.get(next_pos).unwrap() == '.' {
                next.push(((next_pos, dir), 1));
            }
        }
        let next_dirs = match dir {
            (0, _) => vec![(1, 0), (-1, 0)],
            (_, 0) => vec![(0, -1), (0, 1)],
            _ => unreachable!(),
        };
        next.extend(next_dirs.into_iter().map(|nd| ((pos, nd), 1000)));
        next
    }

    fn predecessors(
        &self,
        pos: (usize, usize),
        dir: (isize, isize),
    ) -> Vec<(((usize, usize), (isize, isize)), usize)> {
        let mut next = Vec::new();
        if let Some(next_pos) = self.map.move_in_direction(pos, (-dir.0, -dir.1)) {
            if *self.map.get(next_pos).unwrap() == '.' {
                next.push(((next_pos, dir), 1));
            }
        }
        let next_dirs = match dir {
            (0, _) => vec![(1, 0), (-1, 0)],
            (_, 0) => vec![(0, -1), (0, 1)],
            _ => unreachable!(),
        };
        next.extend(next_dirs.into_iter().map(|nd| ((pos, nd), 1000)));
        next
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    let result = dijkstra(
        &(puzzle.start, (0, 1)),
        |&(pos, dir)| puzzle.successors(pos, dir),
        |&(pos, _)| pos == puzzle.end,
    );
    result.unwrap().1
}

fn explore_up(
    puzzle: &Puzzle,
    current_pos: (usize, usize),
    current_dir: (isize, isize),
    current_cost: usize,
    best_paths: &HashMap<
        ((usize, usize), (isize, isize)),
        (((usize, usize), (isize, isize)), usize),
    >,
    visited: &mut HashSet<(usize, usize)>,
) {
    visited.insert(current_pos);

    if current_pos == puzzle.start && current_dir == (0, 1) {
        return;
    }

    let predecessors = puzzle.predecessors(current_pos, current_dir);

    for predecessor in predecessors {
        if predecessor.0 .0 == puzzle.start && predecessor.0 .1 == (0, 1) {
            if predecessor.1 == current_cost {
                // Predecessor is in one of the optimal paths, explore it
                explore_up(
                    puzzle,
                    predecessor.0 .0,
                    predecessor.0 .1,
                    0,
                    best_paths,
                    visited,
                );
            }
        } else {
            let predecessor_path = best_paths
                .get(&(predecessor.0 .0, predecessor.0 .1))
                .unwrap();
            if predecessor_path.1 + predecessor.1 == current_cost {
                // Predecessor is in one of the optimal paths, explore it
                explore_up(
                    puzzle,
                    predecessor.0 .0,
                    predecessor.0 .1,
                    predecessor_path.1,
                    best_paths,
                    visited,
                );
            }
        }
    }
}

fn part2(puzzle: &Puzzle) -> usize {
    let best_paths = dijkstra_all(&(puzzle.start, (0, 1)), |&(pos, dir)| {
        puzzle.successors(pos, dir)
    });

    let ends = best_paths
        .keys()
        .filter(|(pos, _)| *pos == puzzle.end)
        .copied()
        .collect::<Vec<_>>();

    let minimal_cost = ends
        .iter()
        .map(|e| best_paths.get(e).unwrap())
        .map(|(_, c)| *c)
        .min()
        .unwrap();

    let interesting_ends = ends
        .into_iter()
        .filter(|e| best_paths.get(e).unwrap().1 == minimal_cost)
        .collect::<Vec<_>>();

    let mut visited: HashSet<(usize, usize)> = HashSet::new();

    for interesting_end in interesting_ends {
        explore_up(
            puzzle,
            interesting_end.0,
            interesting_end.1,
            minimal_cost,
            &best_paths,
            &mut visited,
        );
    }

    visited.len()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
