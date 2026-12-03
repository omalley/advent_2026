type Position = u32;

#[derive(Debug)]
pub struct Grid {
  rows: Vec<Vec<Position>>,
  columns: Vec<Vec<Position>>,
}

const SIZE_CAPACITY: usize = 150;

pub fn generator(input: &str) -> Grid {
  let mut rows = Vec::with_capacity(SIZE_CAPACITY);
  let mut columns = Vec::with_capacity(SIZE_CAPACITY);
  for (y, line) in input.lines().enumerate() {
    rows.push(Vec::new());
    for (x, c) in line.chars().enumerate() {
      if y == 0 {
        columns.push(Vec::new());
      }
      if c == '#' {
        rows.last_mut().unwrap().push(x as Position);
        columns[x].push(y as Position);
      }
    }
  }
  Grid{rows, columns}
}

pub fn part1(input: &Grid) -> usize {
  let mut count = 0;
  for (upper, row) in input.rows.iter().enumerate() {
    if row.len() > 1 {
      for (pos, left) in row.iter().enumerate().rev().skip(1) {
        for right in &row[pos+1..] {
          let bottom = upper as Position + right - left;
          if input.columns[*left as usize].contains(&bottom) &&
              input.columns[*right as usize].contains(&bottom) {
            count += 1;
          }
        }
      }
    }
  }
  count
}

pub fn part2(input: &Grid) -> usize {
  0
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
  fn test_part2() {

  }
}
