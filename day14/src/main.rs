use std::{collections::HashSet, convert::Infallible, str::FromStr};

#[derive(Debug, Clone)]
struct Robot {
    velocity: (isize, isize),
    current_pos: (usize, usize),
}

impl Robot {
    fn update_pos(&mut self, w: usize, h: usize) {
        let p = (
            self.current_pos.0 as isize + self.velocity.0,
            self.current_pos.1 as isize + self.velocity.1,
        );

        self.current_pos = (
            p.0.rem_euclid(w as isize) as usize,
            p.1.rem_euclid(h as isize) as usize,
        );
    }
}

impl FromStr for Robot {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let split = s.split(&['=', ',', ' '][..]).collect::<Vec<_>>();
        let start = (
            split.get(1).unwrap().parse::<usize>().unwrap(),
            split.get(2).unwrap().parse::<usize>().unwrap(),
        );
        let velocity = (
            split.get(4).unwrap().parse::<isize>().unwrap(),
            split.get(5).unwrap().parse::<isize>().unwrap(),
        );
        Ok(Robot {
            velocity,
            current_pos: start,
        })
    }
}

fn part1(mut puzzle: Vec<Robot>) -> usize {
    let w = 101;
    let h = 103;

    let mut tl = 0;
    let mut tr = 0;
    let mut bl = 0;
    let mut br = 0;

    (0..100).for_each(|_| puzzle.iter_mut().for_each(|r| r.update_pos(w, h)));

    puzzle.iter().for_each(|r| {
        if r.current_pos.0 < w / 2 {
            if r.current_pos.1 < h / 2 {
                tl += 1;
            }
            if r.current_pos.1 > h / 2 {
                tr += 1;
            }
        }
        if r.current_pos.0 > w / 2 {
            if r.current_pos.1 < h / 2 {
                bl += 1;
            }
            if r.current_pos.1 > h / 2 {
                br += 1;
            }
        }
    });

    tl * tr * bl * br
}

fn display(robots: &[Robot], w: usize, h: usize) {
    let robots_pos = robots.iter().map(|r| r.current_pos).collect::<HashSet<_>>();
    for y in 0..h {
        for x in 0..w {
            if robots_pos.contains(&(x, y)) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
    println!();
}

fn detect_pattern(robots: &[Robot]) -> bool {
    let robots_pos = robots.iter().map(|r| r.current_pos).collect::<HashSet<_>>();

    robots_pos
        .iter()
        .any(|(x, y)| (0..9).all(|inc| robots_pos.contains(&(*x + inc, *y))))
}

fn part2(mut puzzle: Vec<Robot>) -> usize {
    let w = 101;
    let h = 103;

    for s in 0..10000 {
        puzzle.iter_mut().for_each(|r| r.update_pos(w, h));
        if detect_pattern(&puzzle) {
            display(&puzzle, w, h);
            return s + 1;
        }
    }

    0
}

fn parse_input(input: &str) -> Vec<Robot> {
    input
        .lines()
        .map(|l| l.parse::<Robot>().unwrap())
        .collect::<Vec<_>>()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = parse_input(input);

    println!("Part 1 = {}", part1(puzzle.clone()));
    println!("Part 2 = {}", part2(puzzle));
}
