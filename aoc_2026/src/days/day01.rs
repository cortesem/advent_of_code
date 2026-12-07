use std::collections::HashMap;

use crate::solution::Solution;

pub struct Day01;

impl Solution for Day01 {
    type Parsed = Vec<String>;

    fn parse(input: &str) -> Self::Parsed {
        input
            .strip_suffix("\n")
            .unwrap_or("input")
            .split('\n')
            .map(|s| s.to_owned())
            .collect()
    }

    fn part1(parsed: &Self::Parsed) -> String {
        let mut ids = HashMap::new();
        parsed
            .iter()
            .map(|id| {
                let count = ids.entry(id).or_insert(0);
                *count += 1;
            })
            .for_each(drop);

        let mut mult_ids = 1;
        for _ in 0..3 {
            if let Some(max_key) = ids.iter().max_by_key(|e| e.1).map(|(k, _)| (*k).clone()) {
                let max = ids
                    .remove_entry(&max_key)
                    .unwrap()
                    .0
                    .parse::<i64>()
                    .unwrap();
                mult_ids *= max;
            }
        }

        mult_ids.to_string()
    }

    fn part2(parsed: &Self::Parsed) -> String {
        let mut ids = HashMap::new();
        parsed
            .iter()
            .map(|id| {
                let count = ids.entry(id).or_insert(0);
                *count -= 1;
            })
            .for_each(drop);

        let mut mult_ids = 1;
        for _ in 0..3 {
            if let Some(max_key) = ids.iter().max_by_key(|e| e.1).map(|(k, _)| (*k).clone()) {
                let max = ids
                    .remove_entry(&max_key)
                    .unwrap()
                    .0
                    .parse::<i64>()
                    .unwrap();
                mult_ids *= max;
            }
        }

        mult_ids.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn part1_example() {
        assert_eq!(Day01::part1(&Day01::parse(EXAMPLE)), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day01::part2(&Day01::parse(EXAMPLE)), "193050");
    }
}
