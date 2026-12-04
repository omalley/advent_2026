use itertools::Itertools;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
  Red, Orange, Yellow, Green, Blue, Violet,
}

fn parse_color(c: char) -> Option<Color> {
  match c {
    'r' => Some(Color::Red),
    'o' => Some(Color::Orange),
    'y' => Some(Color::Yellow),
    'g' => Some(Color::Green),
    'b' => Some(Color::Blue),
    'v' => Some(Color::Violet),
    '?' => None,
    _ => panic!("Invalid color: {c}"),
  }
}

#[derive(Clone,Debug)]
pub struct Requirement {
  /// what is its global position?
  global: usize,
  /// what is the position in this line?
  position: usize,
  color: Color,
}

fn parse_line(line: &str, start: usize) -> Vec<Requirement> {
  line.trim().chars().enumerate()
      .filter_map(|(position, ch)| {
        let global = start + position;
        Some(Requirement{global, position, color: parse_color(ch)?})})
      .collect()
}

pub fn generator(input: &str) -> Vec<Vec<Requirement>> {
  let mut previous = 0;
  input.lines().map(|line| {
    let reqs = parse_line(line, previous);
    previous += line.len();
    reqs
  }).collect_vec()
}

fn find_shortest_program<F>(requirements: &[Requirement], position: F) -> usize
     where F: Fn(&Requirement) -> usize {
  let mut state: Vec<Option<Color>> = Vec::with_capacity(requirements.len());
  'next_len: for len in 1.. {
    state.iter_mut().for_each(|v| *v = None);
    state.push(None);
    for req in requirements {
      if let Some(old) = state[position(req) % len] && old != req.color {
        continue 'next_len
      }
      state[position(req) % len] = Some(req.color);
    }
    return len;
  }
  unreachable!();
}

pub fn part1(input: &[Vec<Requirement>]) -> usize {
  input.iter().map(|reqs|
        find_shortest_program(reqs, |r| r.position))
      .sum()
}

pub fn part2(input: &[Vec<Requirement>]) -> usize {
  let merged = input.iter().flatten().cloned().collect_vec();
  find_shortest_program(&merged, |r| r.global)
}

#[cfg(test)]
mod tests {
  use super::{generator, part1, part2};

  const INPUT: &str =
"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

  #[test]
  fn test_part1() {
    let data = generator(INPUT);
    assert_eq!(16, part1(&data));
  }

  const INPUT2: &str =
"rro??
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

  #[test]
  fn test_part2() {
    let data = generator(INPUT2);
    assert_eq!(16, part2(&data));
  }
}
