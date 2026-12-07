use crate::solution::Solution;

pub struct Day02;

const WAYPOINTS: &str = "roygbv";

impl Solution for Day02 {
    type Parsed = String;

    fn parse(input: &str) -> Self::Parsed {
        input.strip_suffix("\n").unwrap_or(input).to_string()
    }

    fn part1(parsed: &Self::Parsed) -> String {
        run_program(WAYPOINTS.chars().next().unwrap(), parsed, WAYPOINTS).to_string()
    }

    fn part2(parsed: &Self::Parsed) -> String {
        let new_program = reorganize_program(parsed, WAYPOINTS);
        Day02::part1(&new_program)
    }
}

fn reorganize_program(program: &str, waypoints: &str) -> String {
    let mut program = program.to_string();
    let mut new_program = String::from("");

    // We always start at the first waypoint in the list of waypoints
    let mut waypoint = WAYPOINTS.chars().next().unwrap();
    while !program.is_empty() {
        // strip out current waypoint, and add each instance of it to the new program
        new_program.extend(program.chars().filter(|c| *c == waypoint));
        program = program.chars().filter(|c| *c != waypoint).collect();

        // find the next waypoint, farthest away from current with the remainder of the program
        let waypoint_i = waypoints.chars().position(|c| c == waypoint).unwrap();
        if waypoint_i == 0 {
            waypoint = waypoints.chars().nth(waypoints.len() - 1).unwrap();
        } else {
            waypoint = waypoints.chars().nth(waypoint_i - 1).unwrap();
        }
    }

    new_program
}

fn run_program(current_waypoint: char, program: &str, waypoints: &str) -> i64 {
    if program.is_empty() {
        return 0;
    } else {
        let next_waypoint = program.chars().next().unwrap();
        return get_dist(current_waypoint, next_waypoint, waypoints)
            + run_program(next_waypoint, &program[1..], waypoints); // Not a safe way to index a utf8 string
    }
}

fn get_dist(from: char, to: char, waypoints: &str) -> i64 {
    let from_i = waypoints.chars().position(|c| c == from).unwrap();
    let to_i = waypoints.chars().position(|c| c == to).unwrap();
    let mut dist = to_i as i64 - from_i as i64;
    if dist < 0 {
        dist += waypoints.len() as i64;
    } else if dist == 0 {
        dist = waypoints.len() as i64;
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(Day02::part1(&Day02::parse("obbvb")), "16");
        assert_eq!(Day02::part1(&Day02::parse("roygbv")), "11");
        assert_eq!(Day02::part1(&Day02::parse("vbgyor")), "30");
        assert_eq!(Day02::part1(&Day02::parse("vvvvvv")), "35");
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day02::part2(&Day02::parse("rybryb")), "32");
        assert_eq!(Day02::part2(&Day02::parse("vrvbvg")), "33");
        assert_eq!(Day02::part2(&Day02::parse("groovyyoyo")), "55");
        assert_eq!(Day02::part2(&Day02::parse("roygbvroygbvroygbv")), "103");
    }
}
