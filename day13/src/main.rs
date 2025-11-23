#[derive(Debug)]
struct Machine {
    a: (usize, usize),
    b: (usize, usize),
    prize: (usize, usize),
}

impl Machine {
    fn solve(&self, part2: bool) -> Option<usize> {
        let a = (self.a.0 as f64, self.a.1 as f64);
        let b = (self.b.0 as f64, self.b.1 as f64);
        let prize = if part2 {
            (
                self.prize.0 as f64 + 10000000000000.,
                self.prize.1 as f64 + 10000000000000.,
            )
        } else {
            (self.prize.0 as f64, self.prize.1 as f64)
        };

        let bp = (a.0 * prize.1 - a.1 * prize.0) / (a.0 * b.1 - b.0 * a.1);
        let ap = (prize.0 - b.0 * bp) / a.0;

        let bp = bp.round() as usize;
        let ap = ap.round() as usize;

        if part2 {
            if (ap * self.a.0 + bp * self.b.0 == self.prize.0 + 10000000000000)
                && (ap * self.a.1 + bp * self.b.1 == self.prize.1 + 10000000000000)
            {
                Some(3 * ap + bp)
            } else {
                None
            }
        } else if (ap * self.a.0 + bp * self.b.0 == self.prize.0)
            && (ap * self.a.1 + bp * self.b.1 == self.prize.1)
        {
            Some(3 * ap + bp)
        } else {
            None
        }
    }
}

fn parse_input(input: &str) -> Vec<Machine> {
    let mut res = Vec::new();
    let mut lines = input.lines();

    loop {
        let l = lines.next().unwrap();
        let stra = l.split(&['+', ','][..]).collect::<Vec<_>>();
        let a = (
            stra.get(1).unwrap().parse::<usize>().unwrap(),
            stra.get(3).unwrap().parse::<usize>().unwrap(),
        );

        let l = lines.next().unwrap();
        let strb = l.split(&['+', ','][..]).collect::<Vec<_>>();
        let b = (
            strb.get(1).unwrap().parse::<usize>().unwrap(),
            strb.get(3).unwrap().parse::<usize>().unwrap(),
        );

        let l = lines.next().unwrap();
        let strp = l.split(&['=', ','][..]).collect::<Vec<_>>();
        let prize = (
            strp.get(1).unwrap().parse::<usize>().unwrap(),
            strp.get(3).unwrap().parse::<usize>().unwrap(),
        );

        res.push(Machine { a, b, prize });
        if lines.next().is_none() {
            break;
        }
    }

    res
}

fn part1(machines: &[Machine]) -> usize {
    machines.iter().filter_map(|m| m.solve(false)).sum()
}

fn part2(machines: &[Machine]) -> usize {
    machines.iter().filter_map(|m| m.solve(true)).sum()
}

fn main() {
    let input = include_str!("../input");
    let machines = parse_input(input);
    println!("Part 1 = {}", part1(&machines));
    println!("Part 2 = {}", part2(&machines));
}
