use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let mut count = 0u128;
    let mut map: HashMap<char, u128> = HashMap::new();
    for (i, s) in "roygbv".chars().enumerate() {
        map.insert(s, i.try_into().unwrap());
    }

    let mut current = 'r';
    for s in input.trim_end_matches(['\r', '\n']).chars() {
        let d = (map[&s] + 6 - map[&current]) % 6;
        count += if d == 0 { 6 } else { d };
        current = s;
    }

    count.to_string()
}

pub fn part2(input: &str) -> String {
    let mut chars: Vec<char> = input.trim_ascii_end().chars().collect();
    chars.sort_by_key(|c| "rvbgyo".find(*c).unwrap());
    let mut count = 0u128;
    let mut map: HashMap<char, u128> = HashMap::new();
    for (i, s) in "roygbv".chars().enumerate() {
        map.insert(s, i.try_into().unwrap());
    }

    let mut current = 'r';
    for s in chars {
        let d = (map[&s] + 6 - map[&current]) % 6;
        count += if d == 0 { 6 } else { d };
        current = s;
    }

    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb";
    const EXAMPLE1: &str = "roygbv";
    const EXAMPLE2: &str = "vbgyor";
    const EXAMPLE3: &str = "vvvvvv";

    const EXAMPLE4: &str = "rybryb";
    const EXAMPLE5: &str = "vrvbvg";
    const EXAMPLE6: &str = "groovyyoyo";
    const EXAMPLE7: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "16");
    }

    #[test]
    fn part1_example1() {
        assert_eq!(part1(EXAMPLE1), "11");
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(EXAMPLE2), "30");
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1(EXAMPLE3), "35");
    }

    #[test]
    #[ignore = "fill in example + expected"]
    fn part2_example4() {
        assert_eq!(part2(EXAMPLE4), "32");
    }

    #[test]
    #[ignore = "fill in example + expected"]
    fn part2_example5() {
        assert_eq!(part2(EXAMPLE5), "33");
    }

    #[test]
    #[ignore = "fill in example + expected"]
    fn part2_example6() {
        assert_eq!(part2(EXAMPLE6), "55");
    }

    #[test]
    #[ignore = "fill in example + expected"]
    fn part2_example7() {
        assert_eq!(part2(EXAMPLE7), "103");
    }

    #[test]
    fn real_input() {
        let input = crate::load_input(2).unwrap();
        assert_eq!(part1(&input), "3840");
        assert_eq!(part2(&input), "6493");
    }
}
