use pathfinding::matrix::Matrix;
use std::collections::HashSet;

fn is_loop(puzzle: &Matrix<char>, start_pos: (usize, usize)) -> bool {
    let mut current_pos = start_pos;
    let mut direction = (-1, 0);

    let mut visited = HashSet::new();
    visited.insert((start_pos, direction));

    while let Some(new_pos) = puzzle.move_in_direction(current_pos, direction) {
        if *puzzle.get(new_pos).unwrap() == '.' {
            if !visited.insert((new_pos, direction)) {
                return true;
            }
            current_pos = new_pos;
            continue;
        }
        direction = match direction {
            (-1, 0) => (0, 1),
            (0, 1) => (1, 0),
            (1, 0) => (0, -1),
            (0, -1) => (-1, 0),
            _ => unreachable!(),
        }
    }

    false
}

fn part2(puzzle: &Matrix<char>, start_pos: (usize, usize)) -> usize {
    puzzle
        .items()
        .filter(|(pos, c)| (*pos != start_pos) && (**c != '#'))
        .filter(|(pos, _)| {
            let mut new_puzzle = puzzle.clone();
            *new_puzzle.get_mut(*pos).unwrap() = '#';
            is_loop(&new_puzzle, start_pos)
        })
        .count()
}

fn part1(puzzle: &Matrix<char>, start_pos: (usize, usize)) -> usize {
    let mut visited = HashSet::new();
    visited.insert(start_pos);

    let mut current_pos = start_pos;
    let mut direction = (-1, 0);

    while let Some(new_pos) = puzzle.move_in_direction(current_pos, direction) {
        if *puzzle.get(new_pos).unwrap() == '.' {
            visited.insert(new_pos);
            current_pos = new_pos;
            continue;
        }
        direction = match direction {
            (-1, 0) => (0, 1),
            (0, 1) => (1, 0),
            (1, 0) => (0, -1),
            (0, -1) => (-1, 0),
            _ => unreachable!(),
        }
    }

    visited.len()
}

fn parse_input(input: &str) -> (Matrix<char>, (usize, usize)) {
    let mut res = Matrix::from_rows(input.lines().map(|l| l.chars())).unwrap();
    let (pos, c) = res.items_mut().find(|(_, c)| **c == '^').unwrap();
    *c = '.';
    (res, pos)
}

fn main() {
    let input = include_str!("../input");
    let (puzzle, start_pos) = parse_input(input);
    println!("Part 1 = {}", part1(&puzzle, start_pos));
    println!("Part 2 = {}", part2(&puzzle, start_pos));
}
