use std::collections::HashSet;

use crate::solution::Solution;

#[derive(Debug)]
enum Op {
    Add(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Oct,
    Bksp,
    Nop,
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
            let first_number;
            match first_op {
                Op::Add(val) => first_number = *val,
                Op::Replace { from: 0, to: val } => first_number = *val,
                _ => continue,
            };

            for second_op in ops.iter() {
                let second_number;
                match second_op {
                    Op::Add(val) => second_number = first_number * 10 + val,
                    Op::Multiply(val) => second_number = first_number * val,
                    Op::Divide(val) => second_number = first_number / val,
                    Op::Replace { from: v1, to: v2 } => {
                        second_number = first_number
                            .to_string()
                            .replace(&v1.to_string(), &v2.to_string())
                            .parse::<u64>()
                            .unwrap()
                    }
                    Op::Oct => {
                        second_number = format!("{:o}", first_number).parse::<u64>().unwrap()
                    } // hahaha
                    _ => continue,
                };

                for third_op in ops.iter() {
                    let third_number;
                    match third_op {
                        Op::Add(val) => third_number = second_number * 10 + val,
                        Op::Multiply(val) => third_number = second_number * val,
                        Op::Divide(val) => third_number = second_number / val,
                        Op::Replace { from: v1, to: v2 } => {
                            third_number = second_number
                                .to_string()
                                .replace(&v1.to_string(), &v2.to_string())
                                .parse::<u64>()
                                .unwrap()
                        }
                        Op::Oct => {
                            third_number = format!("{:o}", second_number).parse::<u64>().unwrap()
                        }
                        Op::Bksp => third_number = second_number / 10,
                        _ => third_number = second_number,
                    }
                    numbers.insert(third_number);
                }
            }
        }

        // sum all unique numbers and convert to string.
        numbers.iter().sum::<u64>().to_string()
    }

    fn part2(parsed: &Self::Parsed) -> String {
        String::from("meow")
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

    // #[test]
    // fn part2_example() {
    //     assert_eq!(
    //         Day05::part2(&Day05::parse(
    //             "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r"
    //         )),
    //         "16"
    //     );
    // }
}
