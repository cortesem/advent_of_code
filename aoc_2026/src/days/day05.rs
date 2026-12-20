use std::collections::HashSet;

use crate::solution::Solution;

#[derive(Debug, PartialEq)]
enum Op {
    Add(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Oct,
    Bksp,
    Nop, // This was for part 1, to represent doing 1 or 2 button presses.
}

pub struct Day05;

impl Solution for Day05 {
    type Parsed = Vec<String>;

    fn parse(input: &str) -> Self::Parsed {
        input.trim().split(' ').map(|s| s.to_string()).collect()
    }

    fn part1(parsed: &Self::Parsed) -> String {
        let ops = create_ops(parsed);
        // build a set of all permutations up to 3 entries.
        // From 0, we can only start with additions or conversions that convert from 0.
        // backspace only makes sense as a final operation
        let mut numbers: HashSet<u64> = HashSet::new();
        for first_op in ops.iter() {
            let first_number = push_first_button(first_op);
            if first_number == 0 {
                continue;
            }

            for second_op in ops.iter() {
                let second_number = push_second_button(second_op, first_number);
                if second_number == first_number {
                    continue;
                }

                for third_op in ops.iter() {
                    let third_number = push_remaining_button(third_op, second_number);
                    numbers.insert(third_number);
                }
            }
        }

        // sum all unique numbers and convert to string.
        numbers.iter().sum::<u64>().to_string()
    }

    fn part2(parsed: &Self::Parsed) -> String {
        let ops = create_ops(parsed);
        let mut numbers: HashSet<u64> = HashSet::new();
        for first_op in ops.iter() {
            let first_number = push_first_button(first_op);
            if first_number == 0 {
                continue;
            }

            for second_op in ops.iter() {
                let second_number = push_second_button(second_op, first_number);
                if second_number == first_number {
                    continue;
                }

                find_new_numbers(second_number, &ops, &mut numbers);
            }
        }

        // sum all unique numbers and convert to string.
        numbers.iter().sum::<u64>().to_string()
    }
}

fn find_new_numbers(current: u64, ops: &Vec<Op>, numbers: &mut HashSet<u64>) {
    // If current is already in numbers, then we already found all possibilities from here.
    // also stops us from going into an infinite recursion with backspaces
    if current > 9999 || numbers.contains(&current) {
        return;
    }
    numbers.insert(current);

    for op in ops {
        if *op == Op::Nop {
            continue;
        }

        let next = push_remaining_button(&op, current);
        if current == next {
            continue;
        }
        find_new_numbers(next, ops, numbers);
    }
}

fn push_first_button(op: &Op) -> u64 {
    match op {
        Op::Add(val) => *val,
        Op::Replace { from: 0, to: val } => *val,
        _ => 0,
    }
}

fn push_second_button(op: &Op, current_num: u64) -> u64 {
    match op {
        Op::Add(val) => current_num * 10 + val,
        Op::Multiply(val) => current_num * val,
        Op::Divide(val) => current_num / val,
        Op::Replace { from: v1, to: v2 } => current_num
            .to_string()
            .replace(&v1.to_string(), &v2.to_string())
            .parse::<u64>()
            .unwrap(),
        Op::Oct => format!("{:o}", current_num).parse::<u64>().unwrap(),
        _ => current_num,
    }
}

fn push_remaining_button(op: &Op, current_num: u64) -> u64 {
    match op {
        Op::Add(val) => current_num * 10 + val,
        Op::Multiply(val) => current_num * val,
        Op::Divide(val) => current_num / val,
        Op::Replace { from: v1, to: v2 } => current_num
            .to_string()
            .replace(&v1.to_string(), &v2.to_string())
            .parse::<u64>()
            .unwrap(),
        Op::Oct => format!("{:o}", current_num).parse::<u64>().unwrap(),
        Op::Bksp => current_num / 10,
        _ => current_num,
    }
}

fn create_ops(parsed: &Vec<String>) -> Vec<Op> {
    let mut operations: Vec<Op> = vec![Op::Nop];
    for op in parsed {
        let op = op.strip_circumfix('[', ']').unwrap();

        if op.len() == 1 {
            operations.push(Op::Add(op.parse::<u64>().unwrap()));
            continue;
        }

        match op.chars().next().unwrap() {
            'b' => operations.push(Op::Bksp),
            'o' => operations.push(Op::Oct),
            '*' => operations.push(Op::Multiply(
                op.chars().last().unwrap().to_digit(10).unwrap() as u64,
            )),
            '/' => operations.push(Op::Divide(
                op.chars().last().unwrap().to_digit(10).unwrap() as u64
            )),
            _ => operations.push(Op::Replace {
                from: op.chars().next().unwrap().to_digit(10).unwrap() as u64,
                to: op.chars().last().unwrap().to_digit(10).unwrap() as u64,
            }),
        };
    }

    operations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            Day05::part1(&Day05::parse("[9] [*9] [/2] [1->9] [oct] [bksp]")),
            "4268"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            Day05::part2(&Day05::parse("[9] [*9] [/2] [1->9] [oct] [bksp]")),
            "35332647"
        );
    }
}
