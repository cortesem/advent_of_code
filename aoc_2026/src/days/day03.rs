use crate::solution::Solution;

pub struct Day03;

impl Solution for Day03 {
    type Parsed = Vec<Vec<char>>;

    fn parse(input: &str) -> Self::Parsed {
        input
            .strip_suffix("\n")
            .unwrap_or(input)
            .split("\n")
            .map(|l| l.chars().collect())
            .collect()
    }

    fn part1(parsed: &Self::Parsed) -> String {
        let mut count = 0;

        for i in 0..(parsed.len() - 1) {
            for j in 0..(parsed.len() - 1) {
                if *parsed.get(i).unwrap().get(j).unwrap() == '#' {
                    for k in (j + 1)..(parsed.len()) {
                        if *parsed.get(i).unwrap().get(k).unwrap() == '#' {
                            let dist = k - j;
                            if i + dist > parsed.len() - 1 || j + dist > parsed.len() - 1 {
                                continue;
                            }
                            if *parsed.get(i + dist).unwrap().get(j).unwrap() == '#'
                                && *parsed.get(i + dist).unwrap().get(j + dist).unwrap() == '#'
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }

        count.to_string()
    }

    fn part2(parsed: &Self::Parsed) -> String {
        let mut count = Day03::part1(parsed).parse::<i64>().unwrap();
        for i in 0..(parsed.len() - 1) {
            for j in 1..(parsed.len() - 1) {
                if *parsed.get(i).unwrap().get(j).unwrap() == '#' {
                    // Find the next # -> we want to prioritise finding higher and to the left
                    for l in (i + 1)..parsed.len() {
                        for k in (j + 1)..parsed.len() {
                            // once found, we can use x and y distance to find where the other two should be, if this is a square.
                            if *parsed.get(l).unwrap().get(k).unwrap() == '#' {
                                let h_dist = k - j;
                                let v_dist = l - i;
                                if j >= v_dist
                                    && l + h_dist < parsed.len()
                                    && *parsed.get(i + h_dist).unwrap().get(j - v_dist).unwrap()
                                        == '#'
                                    && *parsed.get(l + h_dist).unwrap().get(k - v_dist).unwrap()
                                        == '#'
                                {
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }

        count.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            Day03::part1(&Day03::parse("#...#\n.....\n.....\n.....\n#...#")),
            "1"
        );
        assert_eq!(
            Day03::part1(&Day03::parse(".#..#\n.....\n.....\n.#..#\n.....")),
            "1"
        );
        assert_eq!(
            Day03::part1(&Day03::parse(".....\n.....\n.##..\n.##..\n.....\n")),
            "1"
        );
        assert_eq!(
            Day03::part1(&Day03::parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n")),
            "1"
        );
        assert_eq!(Day03::part1(&Day03::parse("#..#\n.##.\n.##.\n#..#")), "2");
        assert_eq!(
            Day03::part1(&Day03::parse("#...#\n.....\n..#.#\n.....\n#.#.#\n")),
            "2"
        );
        assert_eq!(
            Day03::part1(&Day03::parse(
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n"
            )),
            "2"
        );
        assert_eq!(
            Day03::part1(&Day03::parse(".##..\n.##.#\n.....\n#.##.\n..##.\n")),
            "2"
        );
        assert_eq!(
            Day03::part1(&Day03::parse("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n")),
            "5"
        );
        assert_eq!(
            Day03::part1(&Day03::parse("#####\n#####\n#####\n#####\n#####\n")),
            "30"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            Day03::part2(&Day03::parse("#...#\n.....\n.....\n.....\n#...#")),
            "1"
        );
        assert_eq!(
            Day03::part2(&Day03::parse(".#...\n....#\n.....\n#....\n...#.\n")),
            "1"
        );
        assert_eq!(
            Day03::part2(&Day03::parse("..#..\n.....\n#...#\n.....\n..#..\n")),
            "1"
        );
        assert_eq!(
            Day03::part2(&Day03::parse(
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n"
            )),
            "1"
        );
        assert_eq!(
            Day03::part2(&Day03::parse(
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n"
            )),
            "6"
        );
        assert_eq!(
            Day03::part2(&Day03::parse(
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n"
            )),
            "6"
        );
        assert_eq!(
            Day03::part2(&Day03::parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n")),
            "5"
        );
        assert_eq!(
            Day03::part2(&Day03::parse(
                "#######\n#######\n#######\n#######\n#######\n#######\n#######\n"
            )),
            "196"
        );
    }
}
