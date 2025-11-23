use std::collections::HashMap;
use std::{convert::Infallible, str::FromStr};

use pathfinding::matrix::Matrix;
use pathfinding::prelude::dijkstra;

#[derive(Debug)]
struct Maze {
    maze: Matrix<char>,
    start: (usize, usize),
    end: (usize, usize),
    path: Option<Vec<(usize, (usize, usize))>>,
}

impl FromStr for Maze {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut maze = Matrix::from_rows(s.lines().map(|l| l.chars())).unwrap();
        let start = maze
            .items()
            .find_map(|(p, c)| (*c == 'S').then_some(p))
            .unwrap();
        let end = maze
            .items()
            .find_map(|(p, c)| (*c == 'E').then_some(p))
            .unwrap();
        *maze.get_mut(start).unwrap() = '.';
        *maze.get_mut(end).unwrap() = '.';

        Ok(Maze {
            maze,
            start,
            end,
            path: None,
        })
    }
}

impl Maze {
    fn solve(&mut self) {
        let result = dijkstra(
            &self.start,
            |&p| {
                self.maze
                    .neighbours(p, false)
                    .filter(|np| *self.maze.get(*np).unwrap() == '.')
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|np| (np, 1))
            },
            |&p| p == self.end,
        )
        .unwrap();

        self.path = Some(result.0.into_iter().enumerate().collect::<Vec<_>>());
    }

    fn solve_with_cheat(&self, max_cheat_time: usize) -> usize {
        let mut res = 0;
        let mut path_map: HashMap<(usize, usize), usize> = HashMap::new();

        for (c, p) in self.path.as_ref().unwrap() {
            path_map.insert(*p, *c);
        }

        for (normal_exit_cost, exit_pos) in self.path.as_ref().unwrap().iter().rev() {
            //let cheat_dist = 2;
            for cheat_dist in 2..=max_cheat_time {
                for (entry_pos, c) in self.maze.items() {
                    if distance(*exit_pos, entry_pos) != cheat_dist || *c != '.' {
                        continue;
                    }
                    let normal_entry_cost = *path_map.get(&entry_pos).unwrap();
                    if normal_entry_cost + cheat_dist < *normal_exit_cost {
                        let gain = *normal_exit_cost - (normal_entry_cost + cheat_dist);
                        if gain >= 100 {
                            res += 1;
                        }
                    }
                }
            }
        }

        res
    }
}

fn distance(a: (usize, usize), b: (usize, usize)) -> usize {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

fn part1(maze: &Maze) -> usize {
    maze.solve_with_cheat(2)
}

fn part2(maze: &Maze) -> usize {
    maze.solve_with_cheat(20)
}

fn main() {
    let input = include_str!("../input");
    let mut maze = input.parse::<Maze>().unwrap();
    maze.solve();
    println!("Part 1 = {}", part1(&maze));
    println!("Part 2 = {}", part2(&maze));
}
