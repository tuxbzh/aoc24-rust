use std::collections::HashSet;

use pathfinding::{matrix::Matrix, undirected::connected_components};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Debug)]
struct Border {
    start: (usize, usize),
    end: (usize, usize),
    in_dir: Direction,
}

fn extend_borders(borders: &mut Vec<Border>, new_border: Border) {
    let mut found = false;

    while let Some(idx) = borders
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            b.in_dir == new_border.in_dir
                && (b.start == new_border.end || b.end == new_border.start)
        })
        .map(|(idx, _)| idx)
        .next()
    {
        found = true;
        let existing_border = borders.remove(idx);
        let merged_border = if existing_border.end == new_border.start {
            Border {
                start: existing_border.start,
                end: new_border.end,
                in_dir: existing_border.in_dir,
            }
        } else {
            Border {
                start: new_border.start,
                end: existing_border.end,
                in_dir: existing_border.in_dir,
            }
        };

        extend_borders(borders, merged_border);
    }

    if !found {
        borders.push(new_border);
    }
}

fn compute_price2(field: &HashSet<((usize, usize), char)>) -> usize {
    let area = field.len();
    let mut borders: Vec<Border> = Vec::new();

    for ((r, c), ch) in field {
        if *r == 0 || !field.contains(&((*r - 1, *c), *ch)) {
            extend_borders(
                &mut borders,
                Border {
                    start: (*r, *c),
                    end: (*r, *c + 1),
                    in_dir: Direction::South,
                },
            );
        }
        if *c == 0 || !field.contains(&((*r, *c - 1), *ch)) {
            extend_borders(
                &mut borders,
                Border {
                    start: (*r, *c),
                    end: (*r + 1, *c),
                    in_dir: Direction::East,
                },
            );
        }
        if !field.contains(&((*r + 1, *c), *ch)) {
            extend_borders(
                &mut borders,
                Border {
                    start: (*r + 1, *c),
                    end: (*r + 1, *c + 1),
                    in_dir: Direction::North,
                },
            );
        }
        if !field.contains(&((*r, *c + 1), *ch)) {
            extend_borders(
                &mut borders,
                Border {
                    start: (*r, *c + 1),
                    end: (*r + 1, *c + 1),
                    in_dir: Direction::West,
                },
            );
        }
    }

    area * borders.len()
}

fn compute_price(field: &HashSet<((usize, usize), char)>) -> usize {
    let area = field.len();
    let mut perim = 0;

    for ((r, c), ch) in field {
        if *r == 0 || !field.contains(&((*r - 1, *c), *ch)) {
            perim += 1;
        }
        if *c == 0 || !field.contains(&((*r, *c - 1), *ch)) {
            perim += 1;
        }
        if !field.contains(&((*r + 1, *c), *ch)) {
            perim += 1;
        }
        if !field.contains(&((*r, *c + 1), *ch)) {
            perim += 1;
        }
    }

    area * perim
}

fn compute(puzzle: &Matrix<char>) -> (usize, usize) {
    let starts = puzzle.items().map(|(p, c)| (p, *c)).collect::<Vec<_>>();

    let fields = connected_components::connected_components(&starts, |(pos, c)| {
        puzzle
            .neighbours(*pos, false)
            .filter(|p| puzzle.get(*p).unwrap() == c)
            .map(|p| (p, *puzzle.get(p).unwrap()))
            .collect::<Vec<_>>()
    });

    (
        fields.iter().map(compute_price).sum::<usize>(),
        fields.iter().map(compute_price2).sum::<usize>(),
    )
}

fn main() {
    let input = include_str!("../input");
    let puzzle = Matrix::from_rows(input.lines().map(|l| l.chars())).unwrap();
    let res = compute(&puzzle);
    println!("Part 1 = {}", res.0);
    println!("Part 2 = {}", res.1);
}
