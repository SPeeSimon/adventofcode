use std::collections::HashSet;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

enum MATCH {
    Exact,
    LeftWildcard,
    RightWildcard,
    None
}


fn compare_indexes(input: &[char], first: usize, second: usize) -> MATCH {
    if input[first] == input[second] {
        MATCH::Exact
    } else if input[first] == '?' {
        MATCH::LeftWildcard
    } else if input[second] == '?' {
        MATCH::RightWildcard
    } else {
        MATCH::None
    }
}


fn find_multiline_instructions(input: &str) -> i32 {
    input.lines().map(find_instructions).sum::<i32>()
}


fn find_instructions(input: &str) -> i32 {
    let mut chars: HashSet<char> = input.chars().collect();
    if chars.contains(&'?') {
        chars.remove(&'?');
    }
    
    let min_instructions = chars.len();
    if min_instructions <= 1 {
        return 1;
    }

    'instr: for needed_instructions in min_instructions..input.len() {
        let mut chunks : Vec<char> = input.chars().collect();

        for i in needed_instructions..input.len() {
            match compare_indexes(&chunks, i - needed_instructions, i) {
                MATCH::Exact | MATCH::LeftWildcard=> {},
                MATCH::RightWildcard => {
                    chunks[i] = chunks[i - needed_instructions];
                },
                MATCH::None => continue 'instr,
            }
        }
        return needed_instructions as i32;
    }    
    input.len() as i32
}



#[cfg(test)]
pub mod day2_tests {
    use super::*;
    use std::fs;
    use itertools::Itertools;


#[test]
fn example1_1() {
    assert_eq!(3, find_instructions("rgbrgbrgbr")); // rgb
    assert_eq!(2, find_instructions("?rv")); // vr
    assert_eq!(5, find_instructions("o??v???y")); // ovyvo
    assert_eq!(4, find_instructions("??bg?v??")); // bvbg
    assert_eq!(1, find_instructions("??b?????")); // b
    assert_eq!(1, find_instructions("???")); // r

    let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    assert_eq!(16, find_multiline_instructions(input));
}


#[test]
fn example2_1() {
    let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    let input = input.lines().join("");
    assert_eq!(16, find_instructions(input.as_str()));
    assert_eq!(16, find_instructions("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"));
}


#[test]
fn part1() {
    let input = fs::read_to_string("src/day4/input1.txt").unwrap();
    let count = find_multiline_instructions(input.as_str());
    assert_ne!(16, count);
    assert_eq!(7823, count);
}


#[test]
fn part2() {
    let input = fs::read_to_string("src/day4/input1.txt").unwrap();
    let input = input.lines().join("");
    let count = find_instructions(input.as_str());
    assert_ne!(16, count);
    assert_ne!(7823, count);
    assert_eq!(1803, count);
}

}