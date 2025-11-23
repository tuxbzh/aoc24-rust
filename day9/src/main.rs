use std::{convert::Infallible, str::FromStr};

#[derive(Debug, Clone)]
struct Block {
    start: usize,
    end: usize,
    file_id: Option<usize>,
}

#[derive(Debug, Clone)]
struct Puzzle {
    blocks: Vec<Block>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut blocks: Vec<Block> = Vec::new();
        let mut current_pos = 0;
        let mut file_id = 0;

        s.chars().enumerate().for_each(|(idx, c)| {
            if let Some(v) = c.to_digit(10) {
                let v = v as usize;

                if v != 0 {
                    blocks.push(Block {
                        start: current_pos,
                        end: current_pos + v - 1,
                        file_id: (idx % 2 == 0).then_some(file_id),
                    });

                    if idx % 2 == 0 {
                        file_id += 1;
                    }
                    current_pos += v;
                }
            }
        });

        Ok(Puzzle { blocks })
    }
}

impl Puzzle {
    fn compact(&self) -> Puzzle {
        let mut new_puzzle = self.clone();

        while let Some(free_block_idx) = new_puzzle.find_first_free_block_idx() {
            if free_block_idx == new_puzzle.blocks.len() - 1 {
                new_puzzle.blocks.remove(free_block_idx);
                break;
            }

            new_puzzle.trim();

            let free_space_size = new_puzzle.blocks.get(free_block_idx).unwrap().end
                - new_puzzle.blocks.get(free_block_idx).unwrap().start
                + 1;

            let last_file_size =
                new_puzzle.blocks.last().unwrap().end - new_puzzle.blocks.last().unwrap().start + 1;

            match last_file_size.cmp(&free_space_size) {
                std::cmp::Ordering::Less => {
                    //println!("Less");
                    let old_free_block = new_puzzle.blocks.get(free_block_idx).unwrap().clone();
                    let old_file_block = new_puzzle.blocks.last().unwrap().clone();

                    new_puzzle.blocks.get_mut(free_block_idx).unwrap().file_id =
                        old_file_block.file_id;
                    new_puzzle.blocks.get_mut(free_block_idx).unwrap().end =
                        old_free_block.start + last_file_size - 1;

                    let new_free_block = Block {
                        start: old_free_block.start + last_file_size,
                        end: old_free_block.end,
                        file_id: None,
                    };

                    new_puzzle.blocks.insert(free_block_idx + 1, new_free_block);
                    new_puzzle.blocks.pop();
                }
                std::cmp::Ordering::Equal => {
                    //println!("Equal");
                    new_puzzle.blocks.get_mut(free_block_idx).unwrap().file_id =
                        new_puzzle.blocks.last().unwrap().file_id;
                    new_puzzle.blocks.pop();
                }
                std::cmp::Ordering::Greater => {
                    //println!("Greater");
                    let old_file_block = new_puzzle.blocks.last().unwrap().clone();

                    new_puzzle.blocks.get_mut(free_block_idx).unwrap().file_id =
                        old_file_block.file_id;

                    new_puzzle.blocks.last_mut().unwrap().end -= free_space_size;
                }
            }
        }

        new_puzzle
    }

    fn defrag(&self) -> Puzzle {
        let mut new_puzzle = self.clone();
        new_puzzle.trim();

        let mut file_id = new_puzzle.blocks.last().unwrap().file_id.unwrap();

        'ml: loop {
            let file_idx = new_puzzle.find_file_idx(file_id).unwrap();
            let file_size = new_puzzle.blocks.get(file_idx).unwrap().end
                - new_puzzle.blocks.get(file_idx).unwrap().start
                + 1;

            for idx in 0..file_idx {
                if new_puzzle.blocks.get(idx).unwrap().file_id.is_none() {
                    let free_size = new_puzzle.blocks.get(idx).unwrap().end
                        - new_puzzle.blocks.get(idx).unwrap().start
                        + 1;

                    if free_size >= file_size {
                        if free_size == file_size {
                            let old_file_block = new_puzzle.blocks.get(file_idx).unwrap().clone();
                            new_puzzle.blocks.get_mut(idx).unwrap().file_id =
                                old_file_block.file_id;
                            new_puzzle.blocks.get_mut(file_idx).unwrap().file_id = None;
                        // No need to concatenate free blocs
                        } else {
                            let old_free_block = new_puzzle.blocks.get(idx).unwrap().clone();
                            let old_file_block = new_puzzle.blocks.get(file_idx).unwrap().clone();

                            new_puzzle.blocks.get_mut(idx).unwrap().file_id =
                                old_file_block.file_id;
                            new_puzzle.blocks.get_mut(idx).unwrap().end =
                                old_free_block.start + file_size - 1;

                            let new_free_block = Block {
                                start: old_free_block.start + file_size,
                                end: old_free_block.end,
                                file_id: None,
                            };

                            new_puzzle.blocks.insert(idx + 1, new_free_block);
                            new_puzzle.blocks.get_mut(file_idx + 1).unwrap().file_id = None;
                        }

                        if file_id == 0 {
                            break 'ml;
                        }
                        file_id -= 1;
                        continue 'ml;
                    }
                }
            }

            if file_id == 0 {
                break;
            }
            file_id -= 1;
        }

        new_puzzle
    }

    fn checksum(&self) -> usize {
        self.blocks
            .iter()
            .map(|b| {
                if let Some(fid) = b.file_id {
                    fid * ((b.end - b.start + 1) * b.start
                        + (b.end - b.start) * (b.end - b.start + 1) / 2)
                } else {
                    0
                }
            })
            .sum()
    }

    fn find_first_free_block_idx(&self) -> Option<usize> {
        self.blocks
            .iter()
            .enumerate()
            .find_map(|(idx, b)| b.file_id.is_none().then_some(idx))
    }

    fn find_file_idx(&self, file_id: usize) -> Option<usize> {
        self.blocks
            .iter()
            .enumerate()
            .find(|(_, b)| matches!(b.file_id, Some(id) if id == file_id))
            .map(|(idx, _)| idx)
    }

    fn trim(&mut self) {
        while self.blocks.last().unwrap().file_id.is_none() {
            self.blocks.pop();
        }
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    let compacted = puzzle.compact();
    compacted.checksum()
}

fn part2(puzzle: &Puzzle) -> usize {
    let defrag = puzzle.defrag();
    defrag.checksum()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
