use std::collections::VecDeque;

use pathfinding::matrix::Matrix;

#[derive(Debug)]
struct Puzzle {
    map: Matrix<char>,
    mvt: VecDeque<char>,
    robot: (usize, usize),
    part2: bool,
}

impl Puzzle {
    fn from_str(s: &str, part2: bool) -> Self {
        let (first, second) = s.split_once("\n\n").unwrap();
        let mut map = if part2 {
            Matrix::from_rows(first.lines().map(|l| {
                l.chars().flat_map(|c| {
                    match c {
                        '#' => "##",
                        'O' => "[]",
                        '.' => "..",
                        '@' => "@.",
                        _ => unreachable!(),
                    }
                    .chars()
                })
            }))
            .unwrap()
        } else {
            Matrix::from_rows(first.lines().map(|l| l.chars())).unwrap()
        };
        let mvt = second
            .lines()
            .flat_map(|l| l.chars())
            .collect::<VecDeque<_>>();
        let mut robot = (0, 0);
        map.items_mut().for_each(|(pos, item)| {
            if *item == '@' {
                robot = pos;
                *item = '.';
            }
        });

        Puzzle {
            map,
            mvt,
            robot,
            part2,
        }
    }

    fn compute_sum(&self) -> usize {
        self.map
            .items()
            .filter_map(|((r, c), item)| (*item == 'O' || *item == '[').then_some(100 * r + c))
            .sum()
    }

    fn can_move2(&self, pos: (usize, usize), dir: (isize, isize)) -> bool {
        if dir.0 != 0 {
            // Vertical motion
            let other_pos = if *self.map.get(pos).unwrap() == '[' {
                (pos.0, pos.1 + 1)
            } else {
                (pos.0, pos.1 - 1)
            };

            let next_pos = self.map.move_in_direction(pos, dir).unwrap();
            let next_other_pos = self.map.move_in_direction(other_pos, dir).unwrap();

            (*self.map.get(next_pos).unwrap() == '.'
                || ((*self.map.get(next_pos).unwrap() == '['
                    || *self.map.get(next_pos).unwrap() == ']')
                    && self.can_move2(next_pos, dir)))
                && (*self.map.get(next_other_pos).unwrap() == '.'
                    || ((*self.map.get(next_other_pos).unwrap() == '['
                        || *self.map.get(next_other_pos).unwrap() == ']')
                        && self.can_move2(next_other_pos, dir)))
        } else {
            // Horizontal motion
            let mut after_last_box = pos;
            loop {
                after_last_box = self.map.move_in_direction(after_last_box, dir).unwrap();
                if *self.map.get(after_last_box).unwrap() != '['
                    && *self.map.get(after_last_box).unwrap() != ']'
                {
                    break;
                }
            }

            *self.map.get(after_last_box).unwrap() == '.'
        }
    }

    fn move_box2(&mut self, pos: (usize, usize), dir: (isize, isize)) {
        if *self.map.get(pos).unwrap() == '.' {
            return;
        }

        if dir.0 != 0 {
            // Vertical motion
            let other_pos = if *self.map.get(pos).unwrap() == '[' {
                (pos.0, pos.1 + 1)
            } else {
                (pos.0, pos.1 - 1)
            };

            let next_pos = self.map.move_in_direction(pos, dir).unwrap();
            let next_other_pos = self.map.move_in_direction(other_pos, dir).unwrap();

            if *self.map.get(next_pos).unwrap() != '.' {
                self.move_box2(next_pos, dir);
            }
            if *self.map.get(next_other_pos).unwrap() != '.' {
                self.move_box2(next_other_pos, dir);
            }

            *self.map.get_mut(next_pos).unwrap() = *self.map.get(pos).unwrap();
            *self.map.get_mut(next_other_pos).unwrap() = *self.map.get(other_pos).unwrap();
            *self.map.get_mut(pos).unwrap() = '.';
            *self.map.get_mut(other_pos).unwrap() = '.';
        } else {
            // Horizontal motion
            let next_pos = self.map.move_in_direction(pos, dir).unwrap();
            if *self.map.get(next_pos).unwrap() != '.' {
                self.move_box2(next_pos, dir);
            }

            *self.map.get_mut(next_pos).unwrap() = *self.map.get(pos).unwrap();
            *self.map.get_mut(pos).unwrap() = '.';
        }
    }

    fn step(&mut self) -> bool {
        if let Some(mvt) = self.mvt.pop_front() {
            let dir = match mvt {
                '<' => (0, -1),
                '>' => (0, 1),
                '^' => (-1, 0),
                'v' => (1, 0),
                _ => unreachable!(),
            };
            let next_pos = self.map.move_in_direction(self.robot, dir).unwrap();

            if *self.map.get(next_pos).unwrap() == '.' {
                self.robot = next_pos;
                return true;
            }

            if *self.map.get(next_pos).unwrap() == '#' {
                return true;
            }

            if !self.part2 {
                let mut after_last_box = next_pos;
                loop {
                    after_last_box = self.map.move_in_direction(after_last_box, dir).unwrap();
                    if *self.map.get(after_last_box).unwrap() != 'O' {
                        break;
                    }
                }

                if *self.map.get(after_last_box).unwrap() == '.' {
                    *self.map.get_mut(next_pos).unwrap() = '.';
                    *self.map.get_mut(after_last_box).unwrap() = 'O';
                    self.robot = next_pos;
                }

                true
            } else {
                if self.can_move2(next_pos, dir) {
                    self.move_box2(next_pos, dir);
                    self.robot = next_pos;
                }

                true
            }
        } else {
            false
        }
    }
}

fn part(mut puzzle: Puzzle) -> usize {
    while puzzle.step() {}
    puzzle.compute_sum()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = Puzzle::from_str(input, false);
    println!("Part 1 = {}", part(puzzle));
    let puzzle = Puzzle::from_str(input, true);
    println!("Part 2 = {}", part(puzzle));
}
