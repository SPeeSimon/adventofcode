use std::collections::HashSet;


fn split_tachyon(room: &str) -> usize {
    let mut beams = HashSet::new();
    let mut splits = 0;

    for line in room.lines() {
        if beams.is_empty() {
            line.char_indices().filter(|(_, c)| *c == 'S').map(|(b,_)| b).for_each(|b| {beams.insert(b);});
        }

        beams = beams.into_iter()
                    .flat_map(|b| {
                        match line.chars().nth(b) {
                            Some(c) => {
                                if c == '^' {
                                    splits += 1;
                                    return Box::new(std::iter::once(b-1).chain(std::iter::once(b+1))) as Box<dyn Iterator<Item=usize>>
                                }
                            },
                            _ => {},
                        }
                        Box::new(std::iter::once(b)) as Box<dyn Iterator<Item=usize>>
                    })
                    .collect();
    }

    splits
}


fn timelines(room: &str) -> usize {
    let mut beams = Vec::new();

    for line in room.lines() {
        if beams.is_empty() {
            line.chars()
                .for_each(|b| {
                    let add = if b == 'S' {1} else {0};
                    beams.push(add);
                });
        }

        line.char_indices()
            .filter(|(_, c)| *c == '^')
            .map(|(i, _)| i)
            .for_each(|i| {
                let timeline = beams[i];
                beams[i] = 0;
                beams[i-1] += timeline;
                beams[i+1] += timeline;
            });
    }

    beams.iter().sum()
}


#[cfg(test)]
pub mod day7_tests {
    use super::*;
    use std::fs;

#[test]
fn example1_1() {
    let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
    let total = split_tachyon(input);
    assert_eq!(21, total);
}


#[test]
fn part1() {
    let input = fs::read_to_string("src/day7/input1.txt").unwrap();
    let total = split_tachyon(input.as_str());
    assert_ne!(21, total);
    assert_eq!(1507, total);
}


#[test]
fn example2_1() {
    let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
    let total = timelines(input);
    assert_eq!(40, total);
}


#[test]
fn part2() {
    let input = fs::read_to_string("src/day7/input1.txt").unwrap();
    let total = timelines(input.as_str());
    assert_ne!(21, total);
    assert_ne!(1507, total);
    assert_eq!(1537373473728, total);
}


}
