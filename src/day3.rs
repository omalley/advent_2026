use array2d::Array2D;

#[derive(Debug)]
pub struct Grid {
  rows: Vec<Vec<usize>>,
  grid: Array2D<bool>,
}

const SIZE_CAPACITY: usize = 150;
const TREE_CHAR: char = '#';

pub fn generator(input: &str) -> Grid {
  let mut rows = Vec::with_capacity(SIZE_CAPACITY);
  let mut grid = Vec::with_capacity(SIZE_CAPACITY);
  for line in input.lines() {
    let mut current_row = Vec::new();
    let mut grid_row = Vec::with_capacity(SIZE_CAPACITY);
    for (x, c) in line.chars().enumerate() {
      if c == '#' {
        current_row.push(x);
      }
      grid_row.push(c == TREE_CHAR);
    }
    rows.push(current_row);
    grid.push(grid_row);
  }
  let grid = Array2D::from_rows(&grid).unwrap();
  Grid{rows, grid}
}

pub fn part1(input: &Grid) -> usize {
  let mut count = 0;
  for (upper, row) in input.rows.iter().enumerate().rev().skip(1) {
    if row.len() > 1 {
      for (pos, left) in row.iter().enumerate().rev().skip(1) {
        for right in &row[pos+1..] {
          let bottom = upper + right - left;
          if input.grid.get(bottom, *left) == Some( &true) &&
              input.grid.get(bottom, *right) == Some( &true) {
            count += 1;
          }
        }
      }
    }
  }
  count
}

pub fn part2(input: &Grid) -> usize {
  let mut count = 0;
  let width = input.grid.num_columns();
  for (upper, row) in input.rows.iter().enumerate().rev().skip(1) {
    for top_x in row.iter().filter(|&&x| x < width - 1) {
      for (drop, row) in input.rows[upper..].iter().enumerate()
          .filter(|(d, _)| *d <= *top_x) {
        for right in row.iter().filter(|&r| *r > *top_x ) {
          let left = *top_x - drop;
          let slide = right - top_x;
          let left_y = upper + slide;
          let bottom = upper + drop + slide;
          let bottom_x = left + slide;
          if input.grid.get(left_y, left) == Some( &true) &&
              input.grid.get(bottom, bottom_x) == Some( &true) {
            count += 1;
          }
        }
      }
    }
  }
  count
}

#[cfg(test)]
mod tests {
  use super::{generator, part1, part2};

  #[test]
  fn test_part1_one() {
    let data = generator(
"#...#
.....
.....
.....
#...#");
    assert_eq!(1, part1(&data));
    let data = generator(
".#..#
.....
.....
.#..#
.....
");
    assert_eq!(1, part1(&data));
    let data = generator(
      ".....
.....
.##..
.##..
.....
");
    assert_eq!(1, part1(&data));
    let data = generator(
      "#.###
.##.#
##.##
.#.#.
.##.#
");
    assert_eq!(1, part1(&data));
  }

  #[test]
  fn test_part1_two() {
    let data = generator(
      "#..#
.##.
.##.
#..#");
    assert_eq!(2, part1(&data));
    let data = generator(
      "#...#
.....
..#.#
.....
#.#.#
");
    assert_eq!(2, part1(&data));
    let data = generator(
      "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
");
    assert_eq!(2, part1(&data));
    let data = generator(
      ".##..
.##.#
.....
#.##.
..##.
");
    assert_eq!(2, part1(&data));
  }

  #[test]
  fn test_part1_more() {
    let data = generator(
      "#.#.#
.....
#.#.#
.....
#.#.#
");
    assert_eq!(5, part1(&data));
    let data = generator(
      "#####
#####
#####
#####
#####
");
    assert_eq!(30, part1(&data));
  }

  #[test]
  fn test_part2_one() {
    let data = generator(
      "#...#
.....
.....
.....
#...#
");
    assert_eq!(1, part2(&data));
    let data = generator(
".#...
....#
.....
#....
...#.
");
    assert_eq!(1, part2(&data));
    let data = generator(
      "..#..
.....
#...#
.....
..#..
");
    assert_eq!(1, part2(&data));
    let data = generator(
      "....#..
.......
#......
.......
......#
.......
..#....
");
    assert_eq!(1, part2(&data));
  }

  #[test]
  fn test_part2_many() {
    let data = generator(
      "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
");
    assert_eq!(6, part2(&data));
    let data = generator(
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
");
    assert_eq!(6, part2(&data));
    let data = generator(
      "#.###
.##.#
##.##
.#.#.
.##.#
");
    assert_eq!(5, part2(&data));
    let data = generator(
      "#######
#######
#######
#######
#######
#######
#######
");
    assert_eq!(196, part2(&data));
  }
}
