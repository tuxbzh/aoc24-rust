use std::{
    collections::{HashMap, HashSet},
    convert::Infallible,
    str::FromStr,
};

use pathfinding::undirected::cliques;

#[derive(Debug)]
struct Puzzle {
    connected: HashMap<String, Vec<String>>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut connected: HashMap<String, Vec<String>> = HashMap::new();
        for l in s.lines() {
            let (left, right) = l.split_once('-').unwrap();
            connected
                .entry(left.to_owned())
                .or_default()
                .push(right.to_owned());
            connected
                .entry(right.to_owned())
                .or_default()
                .push(left.to_owned());
        }
        Ok(Puzzle { connected })
    }
}

impl Puzzle {
    fn build_triplets(&self) -> HashSet<(String, String, String)> {
        let mut res = HashSet::new();
        for a in self.connected.keys() {
            let connected_to_a = self.connected.get(a).unwrap();
            for b in connected_to_a {
                for c in self.connected.get(b).unwrap() {
                    if a == c || !connected_to_a.contains(c) {
                        continue;
                    }
                    res.insert(order_triplet(a.clone(), b.clone(), c.clone()));
                }
            }
        }
        res
    }
}

fn order_triplet(a: String, b: String, c: String) -> (String, String, String) {
    let mut v = vec![a, b, c];
    v.sort_unstable();
    let mut i = v.into_iter();
    (i.next().unwrap(), i.next().unwrap(), i.next().unwrap())
}

fn part1(puzzle: &Puzzle) -> usize {
    let triplets = puzzle.build_triplets();
    dbg!(&triplets);
    triplets
        .iter()
        .filter(|(a, b, c)| a.starts_with("t") || b.starts_with("t") || c.starts_with("t"))
        .count()
}

fn part2(puzzle: &Puzzle) -> String {
    let mut cliques = cliques::maximal_cliques_collect(puzzle.connected.keys(), &mut |a, b| {
        puzzle.connected.get(*a).unwrap().contains(b)
    });
    cliques.sort_unstable_by_key(|l| l.len());
    let largest = cliques.last().unwrap();
    let mut computer_list = largest.iter().cloned().cloned().collect::<Vec<_>>();
    computer_list.sort_unstable();
    computer_list.join(",")
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
