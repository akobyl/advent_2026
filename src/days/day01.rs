use std::collections::HashMap;

fn get_counts(input: &str) -> HashMap<u32, u32> {
    input
        .lines()
        .map(|line| line.trim().parse::<u32>().unwrap())
        .fold(HashMap::new(), |mut m, n| {
            *m.entry(n).or_insert(0u32) += 1;
            m
        })
}

pub fn part1(input: &str) -> String {
    let counts = get_counts(input);

    let mut v: Vec<(u32, u32)> = counts.into_iter().collect();
    v.sort_by_key(|&(_, c)| std::cmp::Reverse(c));

    let result: u32 = v.iter().take(3).map(|&(v, _)| v).product();

    result.to_string()
}

pub fn part2(input: &str) -> String {
    let counts = get_counts(input);

    let mut v: Vec<(u32, u32)> = counts.into_iter().collect();
    v.sort_by_key(|&(_, c)| c);

    let result: u32 = v.iter().take(3).map(|&(v, _)| v).product();

    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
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
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "193050");
    }

    // Once solved, lock in your real answers so refactors can't regress them:
    // #[test]
    // fn real_input() {
    //     let input = crate::load_input(1).unwrap();
    //     assert_eq!(part1(&input), "...");
    // }
}
