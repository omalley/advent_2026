use itertools::Itertools;

type Id = u64;

fn parse_int(s: &str) -> Result<Id, String> {
  s.parse().map_err(|_| format!("Can't parse integer - '{s}'"))
}

pub fn generator(input: &str) -> Vec<Id> {
  input.lines().map(parse_int).try_collect().expect("Can't parse input")
}

/// Given an unsorted list of Ids, group and count them.
/// Sort the output list by those counts from least to most common.
fn generate_counts(input: &[Id]) -> Vec<(usize, Id)> {
  let input = input.iter().sorted().copied().collect_vec();
  let mut counts: Vec<(usize, Id)> = Vec::new();
  for (key, chunk) in &input.iter().chunk_by(|&i| i) {
    counts.push((chunk.count(), *key))
  }
  counts.sort_unstable();
  counts
}

pub fn part1(input: &[Id]) -> Id {
  generate_counts(input).iter().rev().take(3).map(|(_, key)| *key).product()
}

pub fn part2(input: &[Id]) -> Id {
  generate_counts(input).iter().take(3).map(|(_, key)| *key).product()
}

#[cfg(test)]
mod tests {
  use super::{generator, part1, part2};

  const INPUT: &str =
"57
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

  #[test]
  fn test_part1() {
    let data = generator(INPUT);
    assert_eq!(186276, part1(&data));
  }

  #[test]
  fn test_part2() {
    let data = generator(INPUT);
    assert_eq!(193050, part2(&data));
  }
}
