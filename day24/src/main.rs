use std::{collections::HashMap, convert::Infallible, fmt::Display, str::FromStr};

#[derive(Debug, PartialEq, Eq)]
enum BoolFn {
    And,
    Or,
    Xor,
}

impl Display for BoolFn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                BoolFn::And => "AND",
                BoolFn::Or => "OR ",
                BoolFn::Xor => "XOR",
            },
        )
    }
}

#[derive(Debug)]
struct Gate {
    boolfn: BoolFn,
    in1: String,
    in2: String,
    out: String,
}

impl Display for Gate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {} => {}",
            self.in1, self.boolfn, self.in2, self.out
        )
    }
}

#[derive(Debug)]
struct Puzzle {
    wires: HashMap<String, bool>,
    gates: Vec<Gate>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (first_part, last_part) = s.split_once("\n\n").unwrap();
        // Wires
        let wires = first_part
            .lines()
            .map(|l| l.split_once(": ").unwrap())
            .map(|(a, b)| (a.to_owned(), b.parse::<usize>().unwrap() != 0))
            .collect::<HashMap<_, _>>();
        // Gates
        let gates = last_part
            .lines()
            .map(|l| {
                let mut li = l.split_ascii_whitespace();
                let in1 = li.next().unwrap().to_owned();
                let boolfn = match li.next().unwrap() {
                    "AND" => BoolFn::And,
                    "OR" => BoolFn::Or,
                    "XOR" => BoolFn::Xor,
                    _ => unreachable!(),
                };
                let in2 = li.next().unwrap().to_owned();
                li.next();
                let out = li.next().unwrap().to_owned();
                Gate {
                    boolfn,
                    in1,
                    in2,
                    out,
                }
            })
            .collect::<Vec<_>>();

        Ok(Puzzle { wires, gates })
    }
}

impl Puzzle {
    fn run(&mut self) {
        loop {
            let mut modified = false;
            for g in &self.gates {
                if !self.wires.contains_key(&g.in1)
                    || !self.wires.contains_key(&g.in2)
                    || self.wires.contains_key(&g.out)
                {
                    continue;
                }
                let in1 = *self.wires.get(&g.in1).unwrap();
                let in2 = *self.wires.get(&g.in2).unwrap();
                let out = match g.boolfn {
                    BoolFn::And => in1 & in2,
                    BoolFn::Or => in1 | in2,
                    BoolFn::Xor => in1 ^ in2,
                };
                self.wires.insert(g.out.clone(), out);
                modified = true;
            }
            if !modified {
                return;
            }
        }
    }
}

fn part1(puzzle: &mut Puzzle) -> usize {
    puzzle.run();

    let mut i = 0;
    let mut res = 0;
    loop {
        let netname = format!("z{:02}", i);
        if let Some(netval) = puzzle.wires.get(&netname) {
            if *netval {
                res += 2usize.pow(i);
            }
        } else {
            break;
        }
        i += 1;
    }

    res
}

fn part2(puzzle: &Puzzle) {
    // Print z equations
    println!("\nOutput generation\n");
    for i in 0..=45 {
        let z = format!("z{:02}", i);
        let out_gate = puzzle.gates.iter().find(|g| g.out == z).unwrap();
        let prev_gate1 = puzzle.gates.iter().find(|g| g.out == out_gate.in1);
        let prev_gate2 = puzzle.gates.iter().find(|g| g.out == out_gate.in2);

        match prev_gate1 {
            Some(g1) => print!("{} ({} {} {})", out_gate.in1, g1.in1, g1.boolfn, g1.in2),
            None => print!("{}              ", out_gate.in1),
        }
        print!(" {} ", out_gate.boolfn);
        match prev_gate2 {
            Some(g2) => print!("{} ({} {} {})", out_gate.in2, g2.in1, g2.boolfn, g2.in2),
            None => print!("{}              ", out_gate.in2),
        }
        println!(" => {}", out_gate.out);
    }
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = input.parse::<Puzzle>().unwrap();
    println!("{}", part1(&mut puzzle));
    part2(&puzzle);
}
