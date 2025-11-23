use std::collections::HashMap;

use regex::Regex;

fn parse_input(input: &str) -> (Vec<String>, Vec<String>) {
    let mut l = input.lines();
    let lp = l.next().unwrap();
    let patterns = lp.split(", ").map(|s| s.to_owned()).collect::<Vec<_>>();
    l.next();
    let designs = l.map(|s| s.to_owned()).collect::<Vec<_>>();
    (patterns, designs)
}

fn part1(patterns: &[String], designs: &[String]) -> usize {
    let r = format!("^(?:{})+$", patterns.join("|"));
    let re = Regex::new(&r).unwrap();
    designs.iter().filter(|d| re.is_match(d)).count()
}

fn matches(patterns: &[String], design: &str, cache: &mut HashMap<String, usize>) -> usize {
    if design.is_empty() {
        return 1;
    }

    if let Some(r) = cache.get(design) {
        return *r;
    }

    let res = patterns
        .iter()
        .filter_map(|p| {
            design
                .strip_prefix(p)
                .map(|sd| matches(patterns, sd, cache))
        })
        .sum();

    cache.insert(design.to_owned(), res);

    res
}

fn part2(patterns: &[String], designs: &[String]) -> usize {
    let mut cache = HashMap::new();
    designs
        .iter()
        .map(|d| matches(patterns, d, &mut cache))
        .sum()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = parse_input(input);

    println!("Part 1 = {}", part1(&puzzle.0, &puzzle.1));
    println!("Part 2 = {}", part2(&puzzle.0, &puzzle.1));
}
