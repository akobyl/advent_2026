use std::collections::HashSet;

enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

fn parse_buttons(tok: &str) -> Button {
    let s = tok.trim_matches(&['[', ']'][..]);
    if s == "oct" {
        Button::Oct
    } else if s == "bksp" {
        Button::Bksp
    } else if let Some(rest) = s.strip_prefix('*') {
        Button::Mul(rest.parse().unwrap())
    } else if let Some(rest) = s.strip_prefix('/') {
        Button::Div(rest.parse().unwrap())
    } else if let Some((a, b)) = s.split_once("->") {
        Button::Replace(a.parse().unwrap(), b.parse().unwrap())
    } else {
        Button::Append(s.parse().unwrap())
    }
}

impl Button {
    fn apply(&self, n: u64) -> u64 {
        match self {
            Button::Append(a) => n * 10 + a,
            Button::Mul(a) => n * a,
            Button::Div(a) => n / a,
            Button::Replace(a, b) => n
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{:o}", n).parse().unwrap(),
            Button::Bksp => n / 10,
        }
    }
}

fn explore_pt1(n: u64, presses_left: u32, buttons: &[Button], seen: &mut HashSet<u64>) {
    seen.insert(n);
    if presses_left == 0 {
        return;
    }
    for b in buttons {
        let next = b.apply(n);
        explore_pt1(next, presses_left - 1, buttons, seen);
    }
}

fn explore_pt2(n: u64, buttons: &[Button], seen: &mut HashSet<u64>) {
    if !seen.insert(n) {
        return;
    }

    for b in buttons {
        let next = b.apply(n);
        if next <= 9999 {
            explore_pt2(next, buttons, seen);
        }
    }
}

pub fn part1(input: &str) -> String {
    let buttons: Vec<Button> = input.split_whitespace().map(parse_buttons).collect();
    let mut seen: HashSet<u64> = HashSet::new();

    explore_pt1(0, 3, &buttons, &mut seen);

    let result: u64 = seen.iter().sum();
    result.to_string()
}

pub fn part2(input: &str) -> String {
    let buttons: Vec<Button> = input.split_whitespace().map(parse_buttons).collect();
    let mut seen: HashSet<u64> = HashSet::new();

    explore_pt2(0, &buttons, &mut seen);

    let result: u64 = seen.iter().sum();
    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn buttons() {
        assert_eq!(parse_buttons("[9]").apply(123), 1239);
        assert_eq!(parse_buttons("[*9]").apply(123), 1107);
        assert_eq!(parse_buttons("[/7]").apply(21), 3);
        assert_eq!(parse_buttons("[1->8]").apply(101), 808);
        assert_eq!(parse_buttons("[1->8]").apply(200), 200);
        assert_eq!(parse_buttons("[bksp]").apply(202), 20);
        assert_eq!(parse_buttons("[oct]").apply(123), 173);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "4268");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "35332647");
    }

    #[test]
    fn real_input() {
        let input = crate::load_input(5).unwrap();
        assert_eq!(part1(&input), "25131");
        assert_eq!(part2(&input), "40235559");
    }
}
