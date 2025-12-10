use std::{fs, io::Write, str::FromStr, u64};

use geo::{Contains, HasDimensions, dimensions::Dimensions};

#[derive(Debug)]
struct Point {
    x: u64,
    y: u64
}
impl FromStr for Point {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').unwrap();
        Ok(Point { x: x.parse().unwrap(), y: y.parse().unwrap() })
    }
}
#[derive(Debug)]
struct Rectangle<'a> {
    corners: [&'a Point;2],
}
impl<'a> Rectangle<'a> {
    fn from_points(a: &'a Point, b: &'a Point) -> Self {
        Self {
            corners: [a, b],
        }
    }
    fn size(&self) -> u64 {
        (1 + self.corners[0].x.abs_diff(self.corners[1].x)) * (1 + self.corners[0].y.abs_diff(self.corners[1].y))
    }
}



fn create_rectangles(points: &Vec<Point>) -> impl Iterator<Item=Rectangle> {
    points.iter()
            .flat_map(|a| points.iter().map(move |b| (a, b)))
            .map(|(a,b)| Rectangle::from_points(a, b))
}

fn find_largest_rectangle(input: &str) -> u64 {
    let points: Vec<Point> = input.lines().map(|line| Point::from_str(line).unwrap()).collect();

    let biggest_rect = create_rectangles(&points)
                            .reduce(|acc, r| if acc.size() < r.size() {r} else {acc})
                            .unwrap()
                            ;
    println!("size: {}x{}={}", &biggest_rect.corners[0].x.abs_diff(biggest_rect.corners[1].x), &biggest_rect.corners[0].y.abs_diff(biggest_rect.corners[1].y), &biggest_rect.size());
    dbg!(biggest_rect).size()
}

fn find_largest_unobstructed_rectangle(input: &str) -> u64 {
    let mut points: Vec<geo::Coord<>> = input.lines()
                                    .map(|line| line.split_once(',').unwrap())
                                    .map(|(a,b)| geo::Coord::from((a.parse().unwrap(), b.parse().unwrap())))
                                    .collect();
    points.push(points.first().unwrap().clone());
    let linestr = geo::LineString::new(points.clone());
    let outer = geo::Polygon::new(linestr, vec![]);

    let mut biggest_rects: Vec<geo::Rect> = points.iter()
                            .flat_map(|a| points.iter().map(move |b| (a, b)))
                            .map(|(a,b)| geo::Rect::new(a.clone(), b.clone()))
                            .filter(|rect| rect.dimensions() != Dimensions::ZeroDimensional)
                            .collect();
    biggest_rects.sort_by_key(|r| r.width() as u64 * r.height() as u64);
    let biggest_rect = biggest_rects.iter().rev()
                            .filter(|rect| outer.contains(*rect))
                            .next()
                            .unwrap();
    
    (dbg!(biggest_rect).height() as u64 + 1) * (biggest_rect.width() as u64 + 1)
}



#[cfg(test)]
pub mod day9_tests {
    use super::*;
    use std::fs;

#[test]
fn example1_1() {
    let input = "7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";
    let total = find_largest_rectangle(input);
    assert_eq!(50, total);
}


#[test]
fn part1() {
    let input = fs::read_to_string("src/day9/input1.txt").unwrap();
    let total = find_largest_rectangle(input.as_str());
    assert_ne!(50, total);
    assert_eq!(4769758290, total);
}


#[test]
fn example2_1() {
    let input = "7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";
    let total = find_largest_unobstructed_rectangle(input);
    assert_ne!(50, total);
    assert_eq!(24, total);
}


#[test]
fn part2() {
    let input = fs::read_to_string("src/day9/input1.txt").unwrap();
    let total = find_largest_unobstructed_rectangle(input.as_str());
    assert_ne!(50, total);
    assert_ne!(4769758290, total);
    assert_eq!(1588990708, total);
}


}
