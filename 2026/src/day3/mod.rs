use std::{str::FromStr};


pub struct Grid<T> {
    data: Vec<T>,
    cols: usize,
    rows: usize,
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum Floor {
    Tree,
    Ground
}

impl FromStr for Floor {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "#" => Ok(Floor::Tree),
            "." => Ok(Floor::Ground),
            _ => Err(()),
        }
    }
}

impl FromStr for Grid<Floor> {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines: Vec<&str> = s.lines().collect();
        let rows = lines.len();
        let cols = lines[0].len();
        let mut data = Vec::with_capacity(rows * cols);
        for line in lines {
            for c in line.chars() {
                data.push(Floor::from_str(&c.to_string())?);
            }
        }
        Ok(Grid { data, cols, rows })
    }
}

impl<T> Grid<T> {
    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        if x < self.cols && y < self.rows {
            Some(&self.data[y * self.cols + x])
        } else {
            None
        }
    }
}


fn is_square_tree_grid(grid: &Grid<Floor>, x: usize, y: usize, distance: usize) -> bool {
    let tree = Some(&Floor::Tree);
    grid.get(x, y) == tree &&
    grid.get(x + distance, y) == tree &&
    grid.get(x, y + distance) == tree &&
    grid.get(x + distance, y + distance) == tree
}


fn is_diagonal_tree_grid(grid: &Grid<Floor>, x: usize, y: usize, distance: usize) -> bool {
    let tree = Some(&Floor::Tree);
    
    grid.get(x, y) == tree &&
    grid.get(x - distance, y) == tree &&
    grid.get(x, y + distance) == tree &&
    grid.get(x + distance, y + distance) == tree
}



fn find_squares(input: &str) -> i32 {
    let grid = Grid::from_str(input).unwrap();
    let mut count = 0;

    for x in 0..grid.cols {
        for y in 0..grid.rows {
            let index = y * grid.cols + x;
            if let Some(Floor::Tree) = grid.get(x, y) {
                for next_tree_x in x+1..grid.cols {
                    if let Some(Floor::Tree) = grid.get(next_tree_x, y) {
                        // Do something with the next tree
                        let distance = next_tree_x - x;
                        if is_square_tree_grid(&grid, x, y, distance) {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count
}



fn find_squares_with_rotation(input: &str) -> i32 {
    let grid = Grid::from_str(input).unwrap();
    let mut count = 0;

    for x in 0..grid.cols {
        for y in 0..grid.rows {
            let index = y * grid.cols + x;
            if let Some(Floor::Tree) = grid.get(x, y) {
                for next_tree_x in x+1..grid.cols {
                    // Do something with the next tree
                    let distance = next_tree_x - x;
                    if is_square_tree_grid(&grid, x, y, distance) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}



#[cfg(test)]
pub mod day2_tests {
    use super::*;
    use std::fs;


#[test]
fn example1_1() {
    let input = "#...#
.....
.....
.....
#...#";
    assert_eq!(1, find_squares(input));
}


#[test]
fn example1_2() {
    let input = ".#..#
.....
.....
.#..#
.....";
    assert_eq!(1, find_squares(input));
}


#[test]
fn example1_3() {
    let input = ".....
.....
.##..
.##..
.....";
    assert_eq!(1, find_squares(input));
}


#[test]
fn example1_4() {
    let input = "#.###
.##.#
##.##
.#.#.
.##.#";
    assert_eq!(1, find_squares(input));
}


#[test]
fn example1_5() {
    let input = "#..#
.##.
.##.
#..#";
    assert_eq!(2, find_squares(input));
}


#[test]
fn example1_6() {
    let input = "#...#
.....
..#.#
.....
#.#.#";
    assert_eq!(2, find_squares(input));
}


#[test]
fn example1_7() {
    let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    assert_eq!(2, find_squares(input));
}


#[test]
fn example1_8() {
    let input = ".##..
.##.#
.....
#.##.
..##.";
    assert_eq!(2, find_squares(input));
}


#[test]
fn example1_9() {
    let input = "#.#.#
.....
#.#.#
.....
#.#.#";
    assert_eq!(5, find_squares(input));
}


#[test]
fn example1_10() {
    let input = "#####
#####
#####
#####
#####";
    assert_eq!(30, find_squares(input));
}


#[test]
fn example2_1() {
    let input = "#...#
.....
.....
.....
#...#";
    assert_eq!(1, find_squares_with_rotation(input));
}


#[test]
fn example2_2() {
    let input = ".#...
....#
.....
#....
...#.";
    assert_eq!(1, find_squares_with_rotation(input));
}


#[test]
fn example2_3() {
    let input = "..#..
.....
#...#
.....
..#..";
    assert_eq!(1, find_squares_with_rotation(input));
}


#[test]
fn example2_4() {
    let input = "....#..
.......
#......
.......
......#
.......
..#....";
    assert_eq!(1, find_squares_with_rotation(input));
}


#[test]
fn example2_5() {
    let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    assert_eq!(6, find_squares_with_rotation(input));
}


#[test]
fn example2_6() {
    let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    assert_eq!(6, find_squares_with_rotation(input));
}



#[test]
fn example2_7() {
    let input = "#.###
.##.#
##.##
.#.#.
.##.#";
    assert_eq!(5, find_squares_with_rotation(input));
}


#[test]
fn example2_8() {
    let input = "#######
#######
#######
#######
#######
#######
#######";
    assert_eq!(196, find_squares_with_rotation(input));
}


#[test]
fn part1() {
    let input = fs::read_to_string("src/day3/input1.txt").unwrap();
    let count = find_squares(input.as_str());
    assert_ne!(30, count);
    assert_eq!(394, count);
}


#[test]
fn part2() {
    let input = fs::read_to_string("src/day3/input1.txt").unwrap();
    let count = find_squares_with_rotation(input.as_str());
    assert_ne!(30, count);
    assert_ne!(394, count);
    assert_eq!(394, count);
}

}