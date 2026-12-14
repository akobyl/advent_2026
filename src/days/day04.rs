fn fits(input: &[u8], p: usize) -> bool {
    //let chars: Vec<char> = input.chars().collect();
    let mut matcher = vec![b'?'; p];
    input.chunks(p).all(|chunk| {
        chunk.iter().zip(&mut matcher).all(|(&c, m)| {
            if c == b'?' || *m == c {
                true
            } else if *m == b'?' {
                *m = c;
                true
            } else {
                false
            }
        })
    })
}
pub fn part1(input: &str) -> String {
    let mut result = 0;

    for code in input.lines() {
        let bytes = code.as_bytes();
        result += (1..=bytes.len()).find(|&p| fits(bytes, p)).unwrap();
    }
    result.to_string()
}

pub fn part2(input: &str) -> String {
    let s: String = input.lines().collect();
    let bytes = s.as_bytes();

    for p in 1..=bytes.len() {
        if fits(bytes, p) {
            return p.to_string();
        }
    }

    "uh oh".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rro??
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
    fn part1_example1() {
        assert_eq!(part1("o??v???y"), "5");
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1("??bg?v??"), "4");
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1("??b?????"), "1");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "16");
    }

    // Once solved, lock in your real answers so refactors can't regress them:
    #[test]
    fn real_input() {
        let input = crate::load_input(4).unwrap();
        assert_eq!(part1(&input), "7893");
        assert_eq!(part2(&input), "1995");
    }
}
