use std::{convert::Infallible, str::FromStr};

#[derive(Debug)]
struct Computer {
    reg_a: usize,
    reg_b: usize,
    reg_c: usize,
    ip: usize,
    program: Vec<usize>,
}

impl FromStr for Computer {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (regs, pgm) = s.split_once("\n\n").unwrap();
        let mut rl = regs.lines();
        let reg_a = rl
            .next()
            .unwrap()
            .strip_prefix("Register A: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();
        let reg_b = rl
            .next()
            .unwrap()
            .strip_prefix("Register B: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();
        let reg_c = rl
            .next()
            .unwrap()
            .strip_prefix("Register C: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();

        let program = pgm
            .strip_prefix("Program: ")
            .unwrap()
            .split(',')
            .map(|sp| sp.trim().parse::<usize>().unwrap())
            .collect::<Vec<_>>();

        Ok(Computer {
            reg_a,
            reg_b,
            reg_c,
            ip: 0,
            program,
        })
    }
}

impl Computer {
    fn get_combo_operand(&self, operand: usize) -> usize {
        match operand {
            i if (0..=3).contains(&i) => i,
            4 => self.reg_a,
            5 => self.reg_b,
            6 => self.reg_c,
            _ => unreachable!(),
        }
    }

    fn step(&mut self) -> Option<usize> {
        let instruction = self.program[self.ip];
        let operand = self.program[self.ip + 1];

        match instruction {
            0 => {
                // ADV
                let numerator = self.reg_a;
                let denominator = 2usize.pow(self.get_combo_operand(operand) as u32);
                let res = numerator / denominator;
                self.reg_a = res;
                self.ip += 2;
                None
            }
            1 => {
                // BXL
                self.reg_b ^= operand;
                self.ip += 2;
                None
            }
            2 => {
                // BST
                self.reg_b = self.get_combo_operand(operand) % 8;
                self.ip += 2;
                None
            }
            3 => {
                // JNZ
                if self.reg_a != 0 {
                    self.ip = operand;
                } else {
                    self.ip += 2;
                }
                None
            }
            4 => {
                // BXC
                self.reg_b ^= self.reg_c;
                self.ip += 2;
                None
            }
            5 => {
                // OUT
                self.ip += 2;
                Some(self.get_combo_operand(operand) % 8)
            }
            6 => {
                // BDV
                let numerator = self.reg_a;
                let denominator = 2usize.pow(self.get_combo_operand(operand) as u32);
                let res = numerator / denominator;
                self.reg_b = res;
                self.ip += 2;
                None
            }
            7 => {
                // CDV
                let numerator = self.reg_a;
                let denominator = 2usize.pow(self.get_combo_operand(operand) as u32);
                let res = numerator / denominator;
                self.reg_c = res;
                self.ip += 2;
                None
            }
            _ => unreachable!(),
        }
    }

    fn run(&mut self) -> Vec<usize> {
        let mut res = Vec::new();
        while self.ip < self.program.len() {
            if let Some(out) = self.step() {
                res.push(out);
            }
        }
        res
    }
}

fn part1(computer: &mut Computer) -> String {
    let out = computer.run();
    let res = out.iter().map(|i| format!("{i}")).collect::<Vec<_>>();
    res.join(",")
}

fn build_solution(computer: &Computer, a: usize, pos: usize, res: &mut Vec<usize>) {
    let a = a << 3;
    for b in 0..8 {
        let b = b as usize;
        let a = a + b;
        let out = (b ^ (a >> (b ^ 7))) % 8;
        if out == computer.program[pos] {
            if pos == 0 {
                res.push(a);
            } else {
                build_solution(computer, a, pos - 1, res);
            }
        }
    }
}

fn part2(computer: &Computer) -> usize {
    let mut res = Vec::new();
    build_solution(computer, 0, computer.program.len() - 1, &mut res);
    res.into_iter().min().unwrap()
}

fn main() {
    let input = include_str!("../input");
    let mut computer = input.parse::<Computer>().unwrap();
    println!("Part 1 = {}", part1(&mut computer));
    println!("Part 2 = {}", part2(&computer));
}
