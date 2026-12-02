use std::{collections::BTreeMap, fs, print};


fn top_three_product(input: &str) -> u64 {
    let result = input.lines()
        .map(|line| line.parse::<u64>().unwrap())
        .fold(BTreeMap::new(), |mut acc, x| { acc.entry(x).and_modify(|e| *e += 1).or_insert(1); acc });
    let mut two: Vec<i32> = result.values().copied().collect();
    two.sort_by(|a, b| b.cmp(a));
    two.truncate(3);
    println!("{:?}", two);

    let top_keys = result.iter()
          .filter(|(&key, value)| two.contains(value))
          .map(|(&key, &value)| key)
          .collect::<Vec<(u64)>>();
    two.sort_by(|a, b| b.cmp(a));

    let sum = top_keys.iter()
                      .take(3)
                      .product::<u64>();
    sum
}


fn bottom_three_product(input: &str) -> u64 {
    let result = input.lines()
        .map(|line| line.parse::<u64>().unwrap())
        .fold(BTreeMap::new(), |mut acc, x| { acc.entry(x).and_modify(|e| *e += 1).or_insert(1); acc });
    let mut two: Vec<i32> = result.values().copied().collect();
    two.sort();
    two.truncate(3);
    println!("{:?}", two);

    let top_keys = result.iter()
          .filter(|(&key, value)| two.contains(value))
          .map(|(&key, &value)| key)
          .collect::<Vec<(u64)>>();
    two.sort_by(|a, b| b.cmp(a));

    let sum = top_keys.iter()
                      .take(3)
                      .product::<u64>();
    sum
}


#[cfg(test)]
pub mod day2_tests {
    use super::*;
    use std::{collections::{BTreeMap, HashMap}, fs, print};

#[test]
fn example1_1() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    assert_eq!(186276, top_three_product(input));
}


#[test]
fn example2() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    assert_ne!(186276, bottom_three_product(input));
    assert_eq!(193050, bottom_three_product(input));
}


#[test]
fn part1() {
    let input = fs::read_to_string("src/day1/input1.txt").unwrap();
    let sum = top_three_product(input.as_str());

    assert_ne!(186276, sum);
    assert_ne!(8945651, sum);
    assert_eq!(33712536, sum);
}


#[test]
fn part2() {
    let input = fs::read_to_string("src/day1/input1.txt").unwrap();
    let sum = bottom_three_product(input.as_str());

    assert_ne!(186276, sum);
    assert_ne!(33712536, sum);
    assert_eq!(39373224, sum);
}

}