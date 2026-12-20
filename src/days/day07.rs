use std::collections::HashMap;

#[derive(Debug, PartialEq, Clone, Copy, Eq, Hash)]
struct Coordinate(i32, i32);

impl std::fmt::Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[derive(Debug, PartialEq)]
enum Instruction {
    At(String, Coordinate),
    From(String, String, Coordinate),
    Between(String, String, String),
}

fn parse_coordinate(s: &str) -> Coordinate {
    let (x, y) = s.split_once(',').unwrap();
    Coordinate(x.parse().unwrap(), y.parse().unwrap())
}

fn parse_instruction(line: &str) -> Instruction {
    if let Some((name, coords)) = line.split_once(" is at ") {
        Instruction::At(name.to_string(), parse_coordinate(coords))
    } else if let Some((start, end)) = line.split_once(" is between ") {
        let (b1, b2) = end.split_once(" and ").unwrap();
        Instruction::Between(start.to_string(), b1.to_string(), b2.to_string())
    } else if let Some((start, origin)) = line.split_once(" from ") {
        let (name, coord) = start.split_once(" is ").unwrap();
        Instruction::From(
            name.to_string(),
            origin.to_string(),
            parse_coordinate(coord),
        )
    } else {
        panic!("unknown tok {}", line);
    }
}

impl Instruction {
    fn apply(&self, locations: &mut HashMap<String, Coordinate>) -> Option<()> {
        let (name, pos) = match self {
            Instruction::At(name, c) => (name, *c),
            Instruction::From(name, origin, offset) => {
                match (locations.get(name), locations.get(origin)) {
                    (None, Some(pos)) => (name, Coordinate(pos.0 + offset.0, pos.1 + offset.1)),
                    (Some(pos), None) => (origin, Coordinate(pos.0 - offset.0, pos.1 - offset.1)),
                    (None, None) => return None,
                    (Some(_), Some(_)) => return Some(()),
                }
            }
            Instruction::Between(name, a, b) => {
                match (locations.get(name), locations.get(a), locations.get(b)) {
                    (Some(mid), Some(pos_a), None) => {
                        (b, Coordinate(2 * mid.0 - pos_a.0, 2 * mid.1 - pos_a.1))
                    }
                    (Some(mid), None, Some(pos_b)) => {
                        (a, Coordinate(2 * mid.0 - pos_b.0, 2 * mid.1 - pos_b.1))
                    }
                    (None, Some(pos_a), Some(pos_b)) => (
                        name,
                        Coordinate((pos_a.0 + pos_b.0) / 2, (pos_a.1 + pos_b.1) / 2),
                    ),
                    _ => return None,
                }
            }
        };
        locations.insert(name.clone(), pos);
        Some(())
    }
}

pub fn part1(input: &str) -> String {
    let mut instructions: Vec<Instruction> = input.lines().map(parse_instruction).collect();
    let mut locations: HashMap<String, Coordinate> = HashMap::new();
    let mut midpoints = HashMap::new();
    let mut extras = Vec::new();
    for i in &instructions {
        if let Instruction::Between(name, a, b) = i {
            let key = if a < b { (a, b) } else { (b, a) };
            if let Some(existing) = midpoints.insert(key, name) {
                extras.push(Instruction::From(
                    name.clone(),
                    existing.clone(),
                    Coordinate(0, 0),
                ));
            }
        }
    }
    instructions.extend(extras);

    while !locations.contains_key("SHOVEL") {
        let before = instructions.len();
        instructions.retain(|i| i.apply(&mut locations).is_none());
        assert!(instructions.len() < before, "No progress :(");
    }

    locations["SHOVEL"].to_string()
}

pub fn part2(input: &str) -> String {
    let mut instructions: Vec<Instruction> = input.lines().map(parse_instruction).collect();
    let mut locations: HashMap<String, Coordinate> = HashMap::new();
    let mut midpoints = HashMap::new();
    let mut endpoints = HashMap::new();
    let mut origins = HashMap::new();
    let mut desitinations = HashMap::new();
    let mut extras = Vec::new();

    // we have a bunch of equilvalent coordinates to figure out
    for i in &instructions {
        if let Instruction::Between(name, a, b) = i {
            // Same endpoints, equal midpoints
            let key = if a < b { (a, b) } else { (b, a) };
            if let Some(existing) = midpoints.insert(key, name) {
                extras.push(Instruction::From(
                    name.clone(),
                    existing.clone(),
                    Coordinate(0, 0),
                ));
            }

            // Same midpoint and one endpoint
            for (known, other) in [(a, b), (b, a)] {
                if let Some(existing) = endpoints.insert((name, known), other) {
                    extras.push(Instruction::From(
                        other.clone(),
                        existing.clone(),
                        Coordinate(0, 0),
                    ));
                }
            }
        }

        if let Instruction::From(name, origin, offset) = i {
            // Same origin and offset -> equal destination
            if let Some(existing) = origins.insert((origin, offset), name) {
                extras.push(Instruction::From(
                    name.clone(),
                    existing.clone(),
                    Coordinate(0, 0),
                ));
            }
            // Same desitination and offset -> equal origin
            if let Some(existing) = desitinations.insert((name, offset), origin) {
                extras.push(Instruction::From(
                    origin.clone(),
                    existing.clone(),
                    Coordinate(0, 0),
                ));
            }
        }
    }

    println!("pt 2 extras: {}", extras.len());
    instructions.extend(extras);

    let mut cnt = 1;
    while !locations.contains_key("X") {
        println!("{cnt}");
        cnt += 1;
        let before = instructions.len();
        instructions.retain(|i| i.apply(&mut locations).is_none());

        if instructions.len() == before {
            for i in &instructions {
                println!("{i:?}");
            }
        }
        assert!(instructions.len() < before, "No progress :(");
    }

    locations["X"].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_parse_instructions() {
        assert_eq!(
            parse_instruction("A is at 10606,13707"),
            Instruction::At("A".to_string(), Coordinate(10606, 13707))
        );
        assert_eq!(
            parse_instruction("SHOVEL is between F and C"),
            Instruction::Between("SHOVEL".to_string(), "F".to_string(), "C".to_string())
        );
        assert_eq!(
            parse_instruction("C is -91,+60 from D"),
            Instruction::From("C".to_string(), "D".to_string(), Coordinate(-91, 60))
        );
    }
    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    #[test]
    #[ignore = "fill in example + expected"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "");
    }

    // Once solved, lock in your real answers so refactors can't regress them:
    #[test]
    fn real_input() {
        let input = crate::load_input(7).unwrap();
        assert_eq!(part1(&input), "16535,17531");
    }
}
