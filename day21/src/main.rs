use std::collections::HashMap;

// Coordinates : (0,0) = top left ; increase down, right

struct Keypad {
    keys: HashMap<char, (isize, isize)>,
    invalid: (isize, isize),
}

impl Keypad {
    fn new_numeric_keypad() -> Self {
        let mut keys = HashMap::new();
        keys.insert('7', (0, 0));
        keys.insert('8', (1, 0));
        keys.insert('9', (2, 0));
        keys.insert('4', (0, 1));
        keys.insert('5', (1, 1));
        keys.insert('6', (2, 1));
        keys.insert('1', (0, 2));
        keys.insert('2', (1, 2));
        keys.insert('3', (2, 2));
        keys.insert('0', (1, 3));
        keys.insert('A', (2, 3));

        Keypad {
            keys,
            invalid: (0, 3),
        }
    }

    fn new_directional_keypad() -> Self {
        let mut keys = HashMap::new();

        keys.insert('^', (1, 0));
        keys.insert('A', (2, 0));
        keys.insert('<', (0, 1));
        keys.insert('v', (1, 1));
        keys.insert('>', (2, 1));

        Keypad {
            keys,
            invalid: (0, 0),
        }
    }

    fn compute_paths_between_keys(&self, current_pos: char, next_pos: char) -> Vec<String> {
        let mut res = Vec::new();

        let current_p = *self.keys.get(&current_pos).unwrap();
        let next_p = *self.keys.get(&next_pos).unwrap();

        let h_move = next_p.0 - current_p.0;
        let v_move = next_p.1 - current_p.1;

        let hm = std::iter::repeat_n(if h_move > 0 { '>' } else { '<' }, h_move.unsigned_abs())
            .collect::<String>();
        let vm = std::iter::repeat_n(if v_move > 0 { 'v' } else { '^' }, v_move.unsigned_abs())
            .collect::<String>();

        /* Optimal move */
        if h_move > 0 && (current_p.0, current_p.1 + v_move) != self.invalid {
            let mut path = vm;
            path.push_str(&hm);
            path.push('A');
            res.push(path);
            return res;
        }

        if (current_p.0 + h_move, current_p.1) != self.invalid {
            let mut path = hm;
            path.push_str(&vm);
            path.push('A');
            res.push(path);
            return res;
        }

        let mut path = vm;
        path.push_str(&hm);
        path.push('A');
        res.push(path);
        res

        /*
        // First horizontal move
        if (current_p.0 + h_move, current_p.1) != self.invalid && h_move != 0 {
            let path =
                std::iter::repeat_n(if h_move > 0 { '>' } else { '<' }, h_move.unsigned_abs())
                    .chain(std::iter::repeat_n(
                        if v_move > 0 { 'v' } else { '^' },
                        v_move.unsigned_abs(),
                    ))
                    .chain(std::iter::once('A'))
                    .collect::<String>();
            res.push(path);
        }

        // First vertical move
        if (current_p.0, current_p.1 + v_move) != self.invalid && v_move != 0 {
            let path =
                std::iter::repeat_n(if v_move > 0 { 'v' } else { '^' }, v_move.unsigned_abs())
                    .chain(std::iter::repeat_n(
                        if h_move > 0 { '>' } else { '<' },
                        h_move.unsigned_abs(),
                    ))
                    .chain(std::iter::once('A'))
                    .collect::<String>();
            res.push(path);
        }

        if res.is_empty() {
            res.push("A".to_owned());
        }

        res*/
    }

    fn compute_paths_for_sequence(&self, sequence: &str) -> Vec<String> {
        let mut prefixes: Vec<String> = Vec::new();
        let mut prev_key = 'A';

        for key in sequence.chars() {
            let paths = self.compute_paths_between_keys(prev_key, key);
            let mut new_prefixes = Vec::new();

            if prefixes.is_empty() {
                new_prefixes = paths;
            } else {
                for p in paths {
                    for pref in &prefixes {
                        let mut path = pref.clone();
                        path.push_str(&p);
                        new_prefixes.push(path);
                    }
                }
            }
            prefixes = new_prefixes;

            prev_key = key;
        }

        prefixes
    }

    fn compute_transition(&self, transition: (char, char)) -> HashMap<(char, char), usize> {
        let mut res = HashMap::new();

        let path = self.compute_paths_between_keys(transition.0, transition.1);

        let mut full_seq = "A".to_owned();
        full_seq.push_str(path.first().unwrap());

        let fs = full_seq.chars().collect::<Vec<_>>();
        for w in fs.windows(2) {
            *res.entry((w[0], w[1])).or_default() += 1;
        }

        res
    }

    fn process_transition(
        &self,
        transitions: HashMap<(char, char), usize>,
    ) -> HashMap<(char, char), usize> {
        let mut res = HashMap::new();

        for (tr, num) in transitions {
            let new_transitions = self.compute_transition(tr);
            for (new_tr, new_num) in new_transitions {
                *res.entry(new_tr).or_default() += num * new_num;
            }
        }

        res
    }
}

fn sequence_to_transitions(sequence: &str) -> HashMap<(char, char), usize> {
    let mut res = HashMap::new();

    let mut full_seq = "A".to_owned();
    full_seq.push_str(sequence);

    let fs = full_seq.chars().collect::<Vec<_>>();
    for w in fs.windows(2) {
        *res.entry((w[0], w[1])).or_default() += 1;
    }

    res
}

fn solve_part2_transitions(code: &str) -> usize {
    let numeric_keypad = Keypad::new_numeric_keypad();
    let directional_keypad = Keypad::new_directional_keypad();

    let p1 = numeric_keypad.compute_paths_for_sequence(code);
    let mut tr = sequence_to_transitions(p1.first().unwrap());

    for _ in 0..25 {
        tr = directional_keypad.process_transition(tr);
    }

    let len = tr.values().copied().reduce(|acc, e| acc + e).unwrap();
    let val = code.strip_suffix("A").unwrap().parse::<usize>().unwrap();

    len * val
}

fn solve_part1_sequence(code: &str) -> usize {
    let numeric_keypad = Keypad::new_numeric_keypad();
    let directional_keypad = Keypad::new_directional_keypad();

    let p1 = numeric_keypad.compute_paths_for_sequence(code);
    let p2 = p1
        .into_iter()
        .flat_map(|p| directional_keypad.compute_paths_for_sequence(&p))
        .collect::<Vec<_>>();
    let p3 = p2
        .into_iter()
        .flat_map(|p| directional_keypad.compute_paths_for_sequence(&p))
        .collect::<Vec<_>>();

    //dbg!(&p3);
    /*
    println!(
        "{} => {}/{}",
        code,
        p3.iter().map(|p| p.len()).min().unwrap(),
        p3.iter().map(|p| p.len()).max().unwrap()
    );*/

    let val = code.strip_suffix("A").unwrap().parse::<usize>().unwrap();

    p3.into_iter().map(|p| p.len()).min().unwrap() * val
}

fn solve_part1(input: &str) -> usize {
    input
        .lines()
        .map(solve_part1_sequence)
        .reduce(|acc, e| acc + e)
        .unwrap()
}

fn solve_part2(input: &str) -> usize {
    input
        .lines()
        .map(solve_part2_transitions)
        .reduce(|acc, e| acc + e)
        .unwrap()
}

fn main() {
    let input = include_str!("../input");

    println!("Part 1 = {}", solve_part1(input));
    println!("Part 2 = {}", solve_part2(input));
}
