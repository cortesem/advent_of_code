use crate::solution::Solution;

pub struct Day04;

const BARCODE_COLORS: &str = "roygbv";

impl Solution for Day04 {
    type Parsed = Vec<String>;

    fn parse(input: &str) -> Self::Parsed {
        input
            .strip_suffix("\n")
            .unwrap_or(input)
            .split("\n")
            .map(|l| l.to_string())
            .collect()
    }

    fn part1(parsed: &Self::Parsed) -> String {
        let mut total_instructions = 0;
        for line in parsed {
            // Take the first character and try to fit it in the next spot. If it fits, keep it,
            // if spot is '?' skip for now, if doesn't fit, take in the character at that spot and try to repeat.
            let pattern = get_unique(line);
        }

        todo!()
    }

    fn part2(parsed: &Self::Parsed) -> String {
        String::from("meow")
    }
}

fn get_unique(line: &str) -> String {
    let mut result = String::new();
    for c in line.chars() {
        if !result.contains(c) && c != '?' {
            result.push(c);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(Day04::part1(&Day04::parse("rgbrgbrgbr")), "3"); // Simplest case, find the smallest substring of repeating characters, then try it.
        assert_eq!(Day04::part1(&Day04::parse("?rv")), "2"); // If that fails, try shifting the string
        assert_eq!(Day04::part1(&Day04::parse("o??v???y")), "5");
        assert_eq!(Day04::part1(&Day04::parse("??bg?v??")), "4");
        assert_eq!(Day04::part1(&Day04::parse("??b?????")), "1");
        assert_eq!(Day04::part1(&Day04::parse("???")), "1");
        assert_eq!(
            Day04::part1(&Day04::parse(
                "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???"
            )),
            "16"
        );
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(
    //         Day04::part2(&Day04::parse("#...#\n.....\n.....\n.....\n#...#")),
    //         "1"
    //     );
    // }
}
