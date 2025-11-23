use pathfinding::{matrix::Matrix, prelude::dijkstra};

fn parse_input(input: &str) -> Vec<(usize, usize)> {
    input
        .lines()
        .filter_map(|l| l.split_once(','))
        .map(|(l, r)| (l.parse::<usize>().unwrap(), r.parse::<usize>().unwrap()))
        .collect::<Vec<_>>()
}

fn part1(puzzle: &[(usize, usize)]) -> usize {
    let mut space = Matrix::new(71, 71, true);
    puzzle.iter().take(1024).for_each(|p| space[p] = false);
    let result = dijkstra(
        &(0, 0),
        |&(x, y)| {
            space
                .neighbours((x, y), false)
                .filter(|p| space[p])
                .map(|p| (p, 1))
        },
        |&(x, y)| (x == 70) && (y == 70),
    );

    result.unwrap().1
}

fn part2(puzzle: &[(usize, usize)]) -> (usize, usize) {
    let mut space = Matrix::new(71, 71, true);

    for b in puzzle {
        space[b] = false;

        let result = dijkstra(
            &(0, 0),
            |&(x, y)| {
                space
                    .neighbours((x, y), false)
                    .filter(|p| space[p])
                    .map(|p| (p, 1))
            },
            |&(x, y)| (x == 70) && (y == 70),
        );

        if result.is_none() {
            return *b;
        }
    }

    unreachable!()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = parse_input(input);
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {:?}", part2(&puzzle));
}
