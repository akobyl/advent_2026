use std::collections::{HashMap, HashSet};

fn generate_grid(input: &str) -> Vec<Vec<u32>> {
    let links: Vec<(u32, Vec<u32>)> = input
        .lines()
        .map(|line| {
            let (id, rest) = line.split_once("-").unwrap();
            let id: u32 = id.parse().unwrap();
            let ns: Vec<u32> = rest.split(',').map(|n| n.parse().unwrap()).collect();
            (id, ns)
        })
        .collect();

    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    for (id, ns) in links {
        for n in ns {
            graph.entry(id).or_default().push(n);
            graph.entry(n).or_default().push(id);
        }
    }

    let corner = *graph
        .iter()
        .filter(|(_, ns)| ns.len() == 2)
        .map(|(id, _)| id)
        .min()
        .unwrap();

    let mut placed: HashSet<u32> = HashSet::from([corner]);
    let mut cur = corner;
    let mut row = vec![corner];

    loop {
        cur = *graph[&cur]
            .iter()
            .find(|&n| !placed.contains(n) && graph[n].len() < 4)
            .unwrap();

        placed.insert(cur);
        row.push(cur);

        if graph[&cur].len() == 2 {
            break;
        }
    }
    let mut grid: Vec<Vec<u32>> = vec![row];

    loop {
        let row: Vec<u32> = grid
            .last()
            .unwrap()
            .iter()
            .map(|c| *graph[c].iter().find(|&n| !placed.contains(n)).unwrap())
            .collect();
        placed.extend(&row);
        grid.push(row);

        if placed.len() == graph.len() {
            break;
        }
    }

    grid
}

#[allow(dead_code)]
fn print_grid(grid: &[Vec<u32>]) {
    let width = grid
        .iter()
        .flatten()
        .max()
        .map_or(1, |n| n.to_string().len());
    for row in grid {
        for (i, n) in row.iter().enumerate() {
            if i > 0 {
                print!(" ");
            }
            print!("{n:>width$}");
        }
        println!();
    }
}

pub fn part1(input: &str) -> String {
    let grid = generate_grid(input);

    // assume odd
    grid[grid.len() / 2][grid[0].len() / 2].to_string()
}

#[derive(Debug)]
enum Rotation {
    R0,
    R90,
    R180,
    R270,
}

pub fn find_coordinate(grid: &[Vec<u32>], target: u32) -> (isize, isize) {
    grid.iter()
        .enumerate()
        .find_map(|(r, row)| {
            row.iter()
                .position(|&id| id == target)
                .map(|c| (r as isize, c as isize))
        })
        .unwrap()
}

pub fn part2(input: &str) -> String {
    let grid = generate_grid(input);

    let c_1 = find_coordinate(&grid, 1);
    let c_2 = find_coordinate(&grid, 2);
    // let c_3 = find_coordinate(&grid, 3);

    // println!(
    //     "w: {w}, h: {h}, c1: {:?}, c2: {:?}, c_3: {:?}",
    //     c_1, c_2, c_3
    // );

    let delta = (c_1.0 - c_2.0, c_1.1 - c_2.1);

    let (rot, reflected) = match delta {
        (18, -29) => (Rotation::R0, false),
        (-29, -18) => (Rotation::R90, false),
        (-18, 29) => (Rotation::R180, false),
        (29, 18) => (Rotation::R270, false),
        (18, 29) => (Rotation::R0, true),
        (29, -18) => (Rotation::R90, true),
        (-18, -29) => (Rotation::R180, true),
        (-29, 18) => (Rotation::R270, true),
        _ => panic!("Unexpected delta: {delta:?}"),
    };

    // println!("{rot:?}  {reflected}");

    let c_2026 = find_coordinate(&grid, 2026);
    let dr = c_2026.0 - c_1.0;
    let dc = c_2026.1 - c_1.1;

    let (dr, dc) = match rot {
        Rotation::R0 => (dr, dc),
        Rotation::R90 => (-dc, dr),
        Rotation::R180 => (-dr, -dc),
        Rotation::R270 => (dc, -dr),
    };

    let dc = if reflected { -dc } else { dc };

    format!("{},{}", 47 + dr, 30 + dc)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "6");
    }

    // Once solved, lock in your real answers so refactors can't regress them:
    #[test]
    fn real_input() {
        let input = crate::load_input(6).unwrap();
        assert_eq!(part1(&input), "1024");
        assert_eq!(part2(&input), "34,52");
    }
}
