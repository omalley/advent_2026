use std::collections::HashMap;

type Number = u64;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Button {
  Append(Number),
  Times(Number),
  Divide(Number),
  Replace(Number, Number),
  Octal,
  Backspace,
}

impl Button {
  fn octal(value: Number) -> Number {
    let mut result = 0;
    let mut remainder = value;
    let mut power = 1;
    while remainder > 0 {
      let digit = remainder % 8;
      result += power * digit;
      power *= 10;
      remainder /= 8;
    }
    result
  }

  fn replace(value: Number, src: Number, dest: Number) -> Number {
    if value == 0 && src == 0 {
      return dest;
    }
    let mut result = 0;
    let mut remainder = value;
    let mut power = 1;
    while remainder > 0 {
      let mut digit = remainder % 10;
      if digit == src {
        digit = dest;
      }
      result += power * digit;
      power *= 10;
      remainder /= 10;
    }
    result
  }

  fn press(&self, value: Number) -> Number {
    match self {
      Button::Append(d) => value * 10 + *d,
      Button::Times(d) => value * *d,
      Button::Divide(d) => value / *d,
      Button::Replace(d1, d2) => Self::replace(value, *d1, *d2),
      Button::Octal => Self::octal(value),
      Button::Backspace => value / 10,
    }
  }
}

fn parse_int(s: &str) -> Result<Number, String> {
  s.parse().map_err(|_| format!("Can't parse integer - '{s}'"))
}

fn parse_button(s: &str) -> Result<Button, String> {
  let s = s.strip_prefix("[").ok_or(format!("Invalid prefix: {:?}", s))?;
  let s = s.strip_suffix("]").ok_or(format!("Invalid suffix: {:?}", s))?;
  match s {
    "oct" => Ok(Button::Octal),
    "bksp" => Ok(Button::Backspace),
    _ => {
      if let Ok(n) = s.parse::<Number>() {
        Ok(Button::Append(n))
      } else if let Some(n_str) = s.strip_prefix("*") {
        Ok(Button::Times(parse_int(n_str)?))
      } else if let Some(n_str) = s.strip_prefix("/") {
        Ok(Button::Divide(parse_int(n_str)?))
      } else if let Some((left,right)) = s.split_once("->") {
        Ok(Button::Replace(parse_int(left)?, parse_int(right)?))
      } else {
        Err(format!("Invalid button: '{s}'"))
      }
    }
  }
}

pub fn generator(input: &str) -> Vec<Button> {
  input.split_whitespace()
      .map(|w| parse_button(w).unwrap_or_else(|e| panic!("Parse error: {e}")))
      .collect()
}

pub fn part1(buttons: &[Button]) -> Number {
  let mut values = HashMap::new();
  values.insert(0, 0);
  let mut pending: Vec<Number> = vec![0];
  while let Some(n) = pending.pop() {
    let push_count = values.get(&n).copied().unwrap();
    if push_count < 3 {
      for next in buttons.iter().map(|b| b.press(n)) {
        if let Some(n) = values.get_mut(&next) {
          if *n > push_count + 1 {
            *n = push_count + 1;
            if push_count + 1 < 3 {
              pending.push(next);
            }
          }
        } else {
          values.insert(next, push_count + 1);
          if push_count + 1 < 3 {
            pending.push(next);
          }
        }
      }
    }
  }
  values.keys().sum::<Number>()
}

pub fn part2(buttons: &[Button]) -> Number {
  let mut values = [false; 10000];
  let mut pending: Vec<Number> = vec![0];
  while let Some(n) = pending.pop() {
    if !values[n as usize] {
      values[n as usize] = true;
      for next in buttons.iter().map(|b| b.press(n)) {
        if next < 10000 && !values[next as usize] {
          pending.push(next);
        }
      }
    }
  }
  values.iter().enumerate()
      .filter(|(_,v)| **v)
      .map(|(i,_)| i as Number)
      .sum()
}

#[cfg(test)]
mod tests {
  use super::{Button, generator, part1, part2};

  #[test]
  fn test_buttons() {
    assert_eq!(173, Button::octal(123));
    assert_eq!(255, Button::octal(173));
    assert_eq!(808, Button::replace(101, 1, 8));
    assert_eq!(32, Button::Append(2).press(3));
    assert_eq!(12, Button::Times(4).press(3));
    assert_eq!(2, Button::Divide(7).press(16));
    assert_eq!(39495, Button::Replace(1, 9).press(31415));
    assert_eq!(255, Button::Octal.press(173));
    assert_eq!(123, Button::Backspace.press(1234));
  }

  const INPUT: &str =
"[9] [*9] [/2] [1->9] [oct] [bksp]";

  #[test]
  fn test_part1() {
    let data = generator(INPUT);
    assert_eq!(4268, part1(&data));
  }

  #[test]
  fn test_part2() {
    let data = generator(INPUT);
    assert_eq!(35332647, part2(&data));
  }
}
