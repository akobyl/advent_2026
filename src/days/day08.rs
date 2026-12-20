#[derive(Debug, PartialEq, Clone, Eq)]
struct PasswordConfig {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_input(input: &str) -> PasswordConfig {
    let lines: Vec<&str> = input.lines().collect();
    PasswordConfig {
        seed: lines[0].split_once(": ").unwrap().1.to_string(),
        start: lines[1].split_once(": ").unwrap().1.parse().unwrap(),
        length: lines[2].split_once(": ").unwrap().1.parse().unwrap(),
    }
}

fn step(input: &str, step: u32) -> String {
    let n = step as usize;
    let letters: Vec<char> = input.chars().skip(n.saturating_sub(1)).take(n).collect();
    let mut output = input.to_string();
    output.extend(letters.into_iter().rev());
    output
}

fn char_at(seed: &str, position: u64) -> char {
    let seed_len = seed.chars().count() as u128;
    if seed_len <= 1 {
        return seed.chars().next().unwrap();
    }

    let mut pos = u128::from(position);
    let appended_through = |step: u128| step * (step + 1) / 2;

    while pos > seed_len {
        let offset = pos - seed_len;
        let (mut low, mut high) = (1, offset);

        while low < high {
            let mid = low + (high - low) / 2;
            if appended_through(mid) < offset {
                low = mid + 1;
            } else {
                high = mid;
            }
        }

        let step = low;
        let k = offset - appended_through(step - 1);
        pos = 2 * step - k;
    }
    seed.chars().nth((pos - 1) as usize).unwrap()
}

pub fn part1(input: &str) -> String {
    let config = parse_input(input);
    let mut seed = config.seed.clone();
    let mut n = 1;

    while seed.chars().count() < (config.start + config.length) {
        seed = step(&seed, n);
        n += 1;
    }

    let output: String = seed
        .chars()
        .skip(config.start - 1)
        .take(config.length)
        .collect();
    output
}

pub fn part2(input: &str) -> String {
    let PasswordConfig {
        seed,
        start,
        length,
    } = parse_input(input);
    let start = 100_000_000_000_000 + start as u64;

    (start..start + length as u64)
        .map(|pos| char_at(&seed, pos))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_parse_input() {
        assert_eq!(
            parse_input(EXAMPLE),
            PasswordConfig {
                seed: "abcde".to_string(),
                start: 60,
                length: 8
            }
        );
    }

    #[test]
    fn test_step() {
        assert_eq!(step("abcde", 1), "abcdea");
        assert_eq!(step("abcdea", 2), "abcdeacb");
        assert_eq!(
            step("abcdeacbedccaedebcaecdebcaaccdebc", 8),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb"
        );
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn test_char_at() {
        assert_eq!(char_at("abcde", 12), 'c');
        assert_eq!(char_at("abcde", 1), 'a');
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }

    // Once solved, lock in your real answers so refactors can't regress them:
    #[test]
    fn real_input() {
        let input = crate::load_input(8).unwrap();
        assert_eq!(part1(&input), "gvhjrvqpmrhjqpmg");
        assert_eq!(part2(&input), "qvrmgjqpmgvhjqpr");
    }
}
