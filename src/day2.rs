use strum::EnumCount;
use strum_macros::{EnumCount as EnumCountMacro};

#[derive(Clone, Copy, Debug, EnumCountMacro, Eq, PartialEq)]
pub enum Color {
  Red, Orange, Yellow, Green, Blue, Violet,
}

fn parse_color(c: char) -> Result<Color, String> {
  match c {
    'r' => Ok(Color::Red),
    'o' => Ok(Color::Orange),
    'y' => Ok(Color::Yellow),
    'g' => Ok(Color::Green),
    'b' => Ok(Color::Blue),
    'v' => Ok(Color::Violet),
    _ => Err(format!("Invalid color: {c}")),
  }
}

pub fn generator(input: &str) -> Vec<Color> {
  input.chars().filter(|c| !c.is_whitespace()).map(parse_color)
      .collect::<Result<Vec<Color>,String>>().expect("Can't parse input")
}

fn forward(current: usize, command: Color) -> usize {
  let current_color = current % Color::COUNT;
  let new_distance = command as usize;
  if current_color >= new_distance {
    Color::COUNT + new_distance - current_color
  } else {
    new_distance - current_color
  }
}

pub fn part1(input: &[Color]) -> usize {
  let mut distance = 0;
  for next in input {
    distance += forward(distance, *next);
  }
  distance
}

pub fn part2(input: &[Color]) -> usize {
  let mut counts = [0; Color::COUNT];
  for next in input {
    counts[*next as usize] += 1;
  }
  let mut distance = 0;
  for next in [Color::Red, Color::Violet, Color::Blue,
                      Color::Green, Color::Yellow, Color::Orange] {
    if counts[next as usize] > 0 {
      distance += forward(distance, next) + (counts[next as usize] - 1) * Color::COUNT;
    }
  }
  distance
}

#[cfg(test)]
mod tests {
  use super::{generator, part1, part2};

  #[test]
  fn test_part1() {
    let data = generator("obbvb");
    assert_eq!(16, part1(&data));
    let data = generator("roygbv");
    assert_eq!(11, part1(&data));
    let data = generator("vbgyor");
    assert_eq!(30, part1(&data));
    let data = generator("vvvvvv");
    assert_eq!(35, part1(&data));
  }

  #[test]
  fn test_part2() {
    let data = generator("rybryb");
    assert_eq!(32, part2(&data));
    let data = generator("vrvbvg");
    assert_eq!(33, part2(&data));
    let data = generator("groovyyoyo");
    assert_eq!(55, part2(&data));
    let data = generator("roygbvroygbvroygbv");
    assert_eq!(103, part2(&data));
  }
}
