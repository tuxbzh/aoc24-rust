use std::{collections::HashSet, convert::Infallible, str::FromStr};

struct Puzzle {
    prices: Vec<Vec<(usize, isize)>>,
}

impl FromStr for Puzzle {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let prices = s
            .lines()
            .map(|l| l.parse::<usize>().unwrap())
            .map(gen_prices)
            .collect::<Vec<_>>();
        Ok(Puzzle { prices })
    }
}

impl Puzzle {
    fn sequences(&self) -> HashSet<(isize, isize, isize, isize)> {
        self.prices
            .iter()
            .flat_map(|p| p.windows(4).map(|c| (c[0].1, c[1].1, c[2].1, c[3].1)))
            .collect::<HashSet<_>>()
    }
}

fn find_price_with_sequence(
    prices: &[(usize, isize)],
    sequence: (isize, isize, isize, isize),
) -> usize {
    prices
        .windows(4)
        .filter_map(|c| {
            ((c[0].1 == sequence.0)
                && (c[1].1 == sequence.1)
                && (c[2].1 == sequence.2)
                && (c[3].1 == sequence.3))
                .then_some(c[3].0)
        })
        .next()
        .unwrap_or_default()
}

fn find_total_price_with_sequence(
    puzzle: &Puzzle,
    sequence: (isize, isize, isize, isize),
) -> usize {
    puzzle
        .prices
        .iter()
        .map(|p| find_price_with_sequence(p, sequence))
        .reduce(|acc, e| acc + e)
        .unwrap()
}

fn gen_next_secret(mut secret: usize) -> usize {
    secret = (secret ^ (secret * 64)) % 16777216;
    secret = (secret ^ (secret / 32)) % 16777216;
    secret = (secret ^ (secret * 2048)) % 16777216;
    secret
}

fn gen_nth_secret(mut secret: usize, n: usize) -> usize {
    for _ in 0..n {
        secret = gen_next_secret(secret);
    }
    secret
}

fn gen_prices(mut secret: usize) -> Vec<(usize, isize)> {
    let mut price = secret % 10;
    let mut change: isize;
    let mut res = Vec::new();

    for _ in 0..2000 {
        secret = gen_next_secret(secret);
        let new_price = secret % 10;
        change = (new_price as isize) - (price as isize);
        price = new_price;
        res.push((price, change));
    }
    res
}

#[test]
fn test_gen_secret() {
    assert_eq!(15887950, gen_next_secret(123));
    assert_eq!(16495136, gen_next_secret(15887950));
    assert_eq!(527345, gen_next_secret(16495136));
}

#[test]
fn test_gen_nth_secret() {
    assert_eq!(8685429, gen_nth_secret(1, 2000));
    assert_eq!(4700978, gen_nth_secret(10, 2000));
    assert_eq!(15273692, gen_nth_secret(100, 2000));
    assert_eq!(8667524, gen_nth_secret(2024, 2000));
}

fn solve_part1(input: &str) -> usize {
    input
        .lines()
        .map(|l| l.parse::<usize>().unwrap())
        .map(|s| gen_nth_secret(s, 2000))
        .reduce(|acc, s| acc + s)
        .unwrap()
}

fn solve_part2(input: &str) -> usize {
    let puzzle = input.parse::<Puzzle>().unwrap();

    puzzle
        .sequences()
        .iter()
        .map(|s| find_total_price_with_sequence(&puzzle, *s))
        .max()
        .unwrap()
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", solve_part1(input));
    println!("Part 2 = {}", solve_part2(input));
}
