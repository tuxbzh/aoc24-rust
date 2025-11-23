use regex::Regex;

fn part1(input: &str) -> u64 {
    let re = Regex::new(r"mul\((\d{1,3}),(\d{1,3})\)").unwrap();
    re.captures_iter(input)
        .map(|cap| {
            cap.get(1).unwrap().as_str().parse::<u64>().unwrap()
                * cap.get(2).unwrap().as_str().parse::<u64>().unwrap()
        })
        .sum()
}

fn part2(input: &str) -> u64 {
    let re = Regex::new(r"do\(\)|don't\(\)|mul\((\d{1,3}),(\d{1,3})\)").unwrap();
    re.captures_iter(input)
        .fold((0, true), |(res, enable), cap| {
            match cap.get(0).unwrap().as_str() {
                "do()" => (res, true),
                "don't()" => (res, false),
                _ => {
                    if !enable {
                        (res, false)
                    } else {
                        (
                            res + cap.get(1).unwrap().as_str().parse::<u64>().unwrap()
                                * cap.get(2).unwrap().as_str().parse::<u64>().unwrap(),
                            true,
                        )
                    }
                }
            }
        })
        .0
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", part1(input));
    println!("Part 2 = {}", part2(input));
}
