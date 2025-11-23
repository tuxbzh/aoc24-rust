use pathfinding::matrix::Matrix;

fn part1(puzzle: &Matrix<char>) -> usize {
    let mut words = Vec::new();

    // Horizontal
    for r in 0..puzzle.rows {
        let mut w = String::new();
        w.push(*puzzle.get((r, 0)).unwrap());
        w.extend(
            puzzle
                .in_direction((r, 0), (0, 1))
                .map(|coord| puzzle.get(coord).unwrap()),
        );
        words.push(w);
    }

    // Vertical
    for c in 0..puzzle.columns {
        let mut w = String::new();
        w.push(*puzzle.get((0, c)).unwrap());
        w.extend(
            puzzle
                .in_direction((0, c), (1, 0))
                .map(|coord| puzzle.get(coord).unwrap()),
        );
        words.push(w);
    }

    // Diagonal down-right
    for c in 0..puzzle.columns {
        let mut w = String::new();
        w.push(*puzzle.get((0, c)).unwrap());
        w.extend(
            puzzle
                .in_direction((0, c), (1, 1))
                .map(|coord| puzzle.get(coord).unwrap()),
        );
        words.push(w);
    }
    for r in 1..puzzle.rows {
        let mut w = String::new();
        w.push(*puzzle.get((r, 0)).unwrap());
        w.extend(
            puzzle
                .in_direction((r, 0), (1, 1))
                .map(|coord| puzzle.get(coord).unwrap()),
        );
        words.push(w);
    }

    // Diagonal down-left
    for c in 0..puzzle.columns {
        let mut w = String::new();
        w.push(*puzzle.get((0, c)).unwrap());
        w.extend(
            puzzle
                .in_direction((0, c), (1, -1))
                .map(|coord| puzzle.get(coord).unwrap()),
        );
        words.push(w);
    }
    for r in 1..puzzle.rows {
        let mut w = String::new();
        w.push(*puzzle.get((r, puzzle.columns - 1)).unwrap());
        w.extend(
            puzzle
                .in_direction((r, puzzle.columns - 1), (1, -1))
                .map(|coord| puzzle.get(coord).unwrap()),
        );
        words.push(w);
    }

    words
        .iter()
        .map(|w| w.matches("XMAS").count())
        .sum::<usize>()
        + words
            .iter()
            .map(|w| w.matches("SAMX").count())
            .sum::<usize>()
}

fn part2(puzzle: &Matrix<char>) -> usize {
    puzzle
        .items()
        .filter(|((r, c), ch)| {
            if (*r == 0)
                || (*r == puzzle.rows - 1)
                || (*c == 0)
                || (*c == puzzle.columns - 1)
                || (**ch != 'A')
            {
                false
            } else {
                ((*puzzle
                    .get(puzzle.move_in_direction((*r, *c), (-1, -1)).unwrap())
                    .unwrap()
                    == 'M'
                    && *puzzle
                        .get(puzzle.move_in_direction((*r, *c), (1, 1)).unwrap())
                        .unwrap()
                        == 'S')
                    || (*puzzle
                        .get(puzzle.move_in_direction((*r, *c), (-1, -1)).unwrap())
                        .unwrap()
                        == 'S'
                        && *puzzle
                            .get(puzzle.move_in_direction((*r, *c), (1, 1)).unwrap())
                            .unwrap()
                            == 'M'))
                    && ((*puzzle
                        .get(puzzle.move_in_direction((*r, *c), (1, -1)).unwrap())
                        .unwrap()
                        == 'M'
                        && *puzzle
                            .get(puzzle.move_in_direction((*r, *c), (-1, 1)).unwrap())
                            .unwrap()
                            == 'S')
                        || (*puzzle
                            .get(puzzle.move_in_direction((*r, *c), (1, -1)).unwrap())
                            .unwrap()
                            == 'S'
                            && *puzzle
                                .get(puzzle.move_in_direction((*r, *c), (-1, 1)).unwrap())
                                .unwrap()
                                == 'M'))
            }
        })
        .count()
}

fn parse_input(input: &str) -> Matrix<char> {
    Matrix::from_rows(input.lines().map(|l| l.chars())).unwrap()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = parse_input(input);
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
