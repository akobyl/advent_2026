use std::collections::HashSet;

const UP: (isize, isize) = (-1, 0);
const DOWN: (isize, isize) = (1, 0);
const RIGHT: (isize, isize) = (0, 1);
const LEFT: (isize, isize) = (0, -1);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Tile {
    Vertical,
    Horizontal,
    Obstruction,
    F,
    J,
    Seven,
    L,
    Damaged,
}

impl Tile {
    fn cost(&self) -> u64 {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::F => 5,
            Tile::Seven => 7,
            Tile::L => 11,
            Tile::J => 13,
            _ => 0,
        }
    }

    fn connects(&self, dir: (isize, isize)) -> bool {
        match dir {
            (-1, 0) => matches!(self, Self::Vertical | Self::L | Self::J),
            (1, 0) => matches!(self, Self::Vertical | Self::F | Self::Seven),
            (0, -1) => matches!(self, Self::Horizontal | Self::Seven | Self::J),
            (0, 1) => matches!(self, Self::Horizontal | Self::F | Self::L),
            _ => false,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::F),
            '7' => Ok(Self::Seven),
            '#' => Ok(Self::Obstruction),
            'J' => Ok(Self::J),
            'L' => Ok(Self::L),
            '.' => Ok(Self::Damaged),
            _ => Err(c),
        }
    }
}

fn parse_grid(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| Tile::try_from(c).unwrap()).collect())
        .collect()
}

fn score_grid(grid: &[Vec<Tile>]) -> u64 {
    let mut result = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let factor = 1 + 1000 * x as u64 + y as u64;
            result += tile.cost() * factor;
        }
    }
    result
}

fn deduce_tile(grid: &[Vec<Tile>], y: usize, x: usize) -> Option<Tile> {
    let h = grid.len() as isize;
    let w = grid[0].len() as isize;
    let neighbors = [UP, DOWN, LEFT, RIGHT];
    let (yi, xi) = (y as isize, x as isize);
    let at = |grid: &[Vec<Tile>], y: isize, x: isize| -> Tile {
        if y >= 0 && y < h && x >= 0 && x < w {
            grid[y as usize][x as usize]
        } else {
            Tile::Obstruction
        }
    };

    if grid[y][x] != Tile::Damaged {
        return None;
    }

    let mut required = Vec::new();
    let mut possible = Vec::new();

    for (dy, dx) in neighbors {
        let tile = at(grid, yi + dy, xi + dx);

        if tile == Tile::Damaged {
            possible.push((dy, dx))
        } else if tile.connects((-dy, -dx)) {
            required.push((dy, dx));
            possible.push((dy, dx));
        }
    }

    let dirs = if required.len() == 2 {
        &required
    } else if possible.len() == 2 {
        &possible
    } else {
        return None;
    };

    match dirs.as_slice() {
        [UP, DOWN] => Some(Tile::Vertical),
        [LEFT, RIGHT] => Some(Tile::Horizontal),
        [UP, LEFT] => Some(Tile::J),
        [UP, RIGHT] => Some(Tile::L),
        [DOWN, LEFT] => Some(Tile::Seven),
        [DOWN, RIGHT] => Some(Tile::F),
        _ => panic!("uh oh: {:?}", dirs),
    }
}

fn propogate_traces(grid: &mut [Vec<Tile>]) {
    let mut changed = true;
    while changed {
        changed = false;

        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if let Some(tile) = deduce_tile(grid, y, x) {
                    grid[y][x] = tile;
                    changed = true;
                }
            }
        }
    }
}

enum BoardState {
    Incomplete,
    Invalid,
    Solved,
}

fn check_board(grid: &[Vec<Tile>]) -> BoardState {
    let neighbors = [UP, DOWN, LEFT, RIGHT];
    let mut seen = HashSet::new();
    let total = grid
        .iter()
        .flatten()
        .filter(|&&tile| tile != Tile::Obstruction)
        .count();

    if total == 0 {
        return BoardState::Invalid;
    }

    for (y, row) in grid.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            if matches!(tile, Tile::Obstruction | Tile::Damaged) || seen.contains(&(y, x)) {
                continue;
            }

            let mut stack = vec![(y, x)];
            let mut open = false;
            let before = seen.len();

            while let Some((y, x)) = stack.pop() {
                if !seen.insert((y, x)) {
                    continue;
                }

                for (dy, dx) in neighbors {
                    if !grid[y][x].connects((dy, dx)) {
                        continue;
                    }

                    let ny = y.wrapping_add_signed(dy);
                    let nx = x.wrapping_add_signed(dx);

                    let Some(&neighbor) = grid.get(ny).and_then(|row| row.get(nx)) else {
                        return BoardState::Invalid;
                    };

                    match neighbor {
                        Tile::Damaged => open = true,
                        t if t.connects((-dy, -dx)) => stack.push((ny, nx)),
                        _ => return BoardState::Invalid,
                    }
                }
            }

            let size = seen.len() - before;

            if !open {
                return if size == total {
                    BoardState::Solved
                } else {
                    BoardState::Invalid
                };
            }
        }
    }

    BoardState::Incomplete
}

fn candidates(grid: &[Vec<Tile>], y: usize, x: usize) -> Vec<Tile> {
    use Tile::*;

    [Vertical, Horizontal, F, Seven, L, J]
        .into_iter()
        .filter(|tile| {
            [UP, DOWN, LEFT, RIGHT].into_iter().all(|(dy, dx)| {
                let ny = y.wrapping_add_signed(dy);
                let nx = x.wrapping_add_signed(dx);

                let neighbor = grid
                    .get(ny)
                    .and_then(|row| row.get(nx))
                    .copied()
                    .unwrap_or(Obstruction);

                neighbor == Damaged || tile.connects((dy, dx)) == neighbor.connects((-dy, -dx))
            })
        })
        .collect()
}

pub fn part1(input: &str) -> String {
    let mut grid = parse_grid(input);

    propogate_traces(&mut grid);
    score_grid(&grid).to_string()
}

pub fn part2(input: &str) -> String {
    let grid = parse_grid(input);

    fn dfs(mut grid: Vec<Vec<Tile>>) -> Option<Vec<Vec<Tile>>> {
        propogate_traces(&mut grid);

        match check_board(&grid) {
            BoardState::Invalid => return None,
            BoardState::Solved => return Some(grid),
            BoardState::Incomplete => {}
        }

        let (y, x) = grid.iter().enumerate().find_map(|(y, row)| {
            row.iter()
                .position(|&tile| tile == Tile::Damaged)
                .map(|x| (y, x))
        })?;

        for guess in candidates(&grid, y, x) {
            let mut branch = grid.clone();
            branch[y][x] = guess;

            if let Some(solved) = dfs(branch) {
                return Some(solved);
            }
        }

        None
    }

    let solved = dfs(grid).expect("No valid loop found :(");

    score_grid(&solved).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..";

    #[test]
    fn test_parse_grid() {
        let grid = parse_grid(EXAMPLE);
        assert_eq!(grid[0][0], Tile::Damaged);
        assert_eq!(grid[1][0], Tile::Damaged);
        assert_eq!(grid[2][0], Tile::F);
        assert_eq!(grid[3][0], Tile::L);
        assert_eq!(grid[0][3], Tile::Obstruction);
    }

    #[test]
    fn test_score_grid() {
        let grid = parse_grid(
            "F-7
|#|
L-J",
        );
        assert_eq!(score_grid(&grid), 50104);

        let grid = parse_grid(
            "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J",
        );
        assert_eq!(score_grid(&grid), 1853455);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "290521");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "662985");
    }

    // Once solved, lock in your real answers so refactors can't regress them:
    #[test]
    fn real_input() {
        let input = crate::load_input(9).unwrap();
        assert_eq!(part1(&input), "8055225925");
        assert_eq!(part2(&input), "8748049684");
    }
}
