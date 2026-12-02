use std::{str::FromStr};


const WAYPOINT_PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

enum ColorPattern {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl FromStr for ColorPattern {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(ColorPattern::Red),
            "o" => Ok(ColorPattern::Orange),
            "y" => Ok(ColorPattern::Yellow),
            "g" => Ok(ColorPattern::Green),
            "b" => Ok(ColorPattern::Blue),
            "v" => Ok(ColorPattern::Violet),
            _ => Err(()),
        }
    }
}


fn run_program(input: &str) -> i32 {
    input.chars()
         .map(|c| WAYPOINT_PATTERN.iter().enumerate().find(|(_, &ch)| ch == c).map(|(i, _)| i).unwrap())
         .fold((0, 0i32), |(prev_idx, sum_steps), curr| {
            if prev_idx < curr {
                (curr, sum_steps + (curr - prev_idx) as i32)
            } else {
                (curr, sum_steps + (curr + WAYPOINT_PATTERN.len() - prev_idx) as i32)
            }
         }).1
}


fn run_max_program(input: &str) -> i32 {
    let mut waypoints: Vec<char> = input.chars().collect();
    waypoints.sort_by(|a, b| {
        if a == b {
            return std::cmp::Ordering::Equal;
        }
        if (*a == 'r') {
            return std::cmp::Ordering::Less;
        }
        if (*b == 'r') {
            return std::cmp::Ordering::Greater;
        }
        let idx_a = WAYPOINT_PATTERN.iter().position(|&ch| ch == *a).unwrap();
        let idx_b = WAYPOINT_PATTERN.iter().position(|&ch| ch == *b).unwrap();
        idx_b.cmp(&idx_a)
    });
         
    run_program(&waypoints.iter().collect::<String>())
}



#[cfg(test)]
pub mod day2_tests {
    use super::*;
    use std::fs;

#[test]
fn example1_1() {
    assert_eq!(16, run_program("obbvb"));
    assert_eq!(11, run_program("roygbv"));
    assert_eq!(30, run_program("vbgyor"));
    assert_eq!(35, run_program("vvvvvv"));
}


#[test]
fn example2() {
    assert_eq!(32, run_max_program("rybryb"));
    assert_eq!(33, run_max_program("vrvbvg"));
    assert_eq!(55, run_max_program("groovyyoyo"));
    assert_eq!(103, run_max_program("roygbvroygbvroygbv"));
}


#[test]
fn part1() {
    let input = fs::read_to_string("src/day2/input1.txt").unwrap();
    let sum = run_program(input.as_str().trim());

    assert_ne!(186276, sum);
    assert_eq!(3937, sum);
}


#[test]
fn part2() {
    let input = fs::read_to_string("src/day2/input1.txt").unwrap();
    let sum = run_max_program(input.as_str().trim());

    assert_ne!(186276, sum);
    assert_ne!(3937, sum);
    assert_eq!(6397, sum);
}

}