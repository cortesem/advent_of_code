use crate::solution::Solution;

pub struct Day04;

impl Solution for Day04 {
    type Parsed = Vec<String>;

    fn parse(input: &str) -> Self::Parsed {
        input.trim().lines().map(|l| l.to_string()).collect()
    }

    fn part1(parsed: &Self::Parsed) -> String {
        let mut total_instructions = 0;
        for line in parsed {
            // Keep trying the 'current' prefix until we can match it across the entire barcode.. Allow the prefix to test 'past' the len of the barcode..
            // Set the current preifx, starts at the first char.
            let mut prefix = line.chars().next().unwrap().to_string();
            loop {
                // Test if the prefix fits across the entire barcode.
                let prefix_len = prefix.len();
                let mut l = line.as_str();
                'next_prefix: while !l.is_empty() {
                    // either take the current full len chunk, or get back the len of the final chunk
                    let split_ind = match l.char_indices().nth(prefix_len) {
                        Some((ind, _)) => ind,
                        None => l.len(),
                    };
                    let (chunk, remainder) = l.split_at(split_ind);
                    l = remainder;
                    // test the current chunk against current prefix
                    for (ind, ch) in chunk.char_indices() {
                        if ch == '?' {
                            continue;
                        }
                        // if prefix has ? here, change it to what ever chunk has.
                        if prefix.chars().nth(ind).unwrap() == '?' {
                            prefix.replace_range(ind..ind + 1, &ch.to_string());
                        }
                        // if prfix and chunk are the same continue, otherwise, chars do not match and we need to extend prefix by 1 char, and break
                        else if prefix.chars().nth(ind).unwrap() != ch {
                            prefix = line.chars().take(prefix_len + 1).collect();
                            break 'next_prefix;
                        }
                    }
                }
                // if prefix.len and prefix_len are the same (we didnt extend prefix and finished the loop), we have found the smallest prefix.
                if prefix.len() == prefix_len {
                    total_instructions += prefix_len;
                    break;
                }
            }
        }

        total_instructions.to_string()
    }

    fn part2(parsed: &Self::Parsed) -> String {
        let gross: Self::Parsed = vec![parsed.concat()];
        Day04::part1(&gross)
    }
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

    #[test]
    fn part2_example() {
        assert_eq!(
            Day04::part2(&Day04::parse(
                "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r"
            )),
            "16"
        );
    }
}
