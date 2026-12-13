pub fn part1(input: &str) -> String {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();

    let mut result = 0;

    for y in 0..grid.len() - 1 {
        for x in 0..grid[0].len() - 1 {
            if grid[y][x] {
                let max_y = grid.len() - y;
                let max_x = grid[0].len() - x;
                let max_size: usize = max_x.min(max_y);

                for i in 1..max_size {
                    // straight case
                    if grid[y + i][x] && grid[y][x + i] && grid[y + i][x + i] {
                        result += 1;
                    }
                }
            }
        }
    }

    result.to_string()
}

pub fn part2(input: &str) -> String {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();

    let mut result = 0;

    let h = grid.len() as isize;
    let w = grid[0].len() as isize;

    let at = |y: isize, x: isize| -> bool {
        y >= 0 && y < h && x >= 0 && x < w && grid[y as usize][x as usize]
    };

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] {
                for i in 1..grid.len() - y {
                    let ii = i as isize;
                    let yi = y as isize;
                    let xi = x as isize;

                    // rotation case
                    for r in 0..i as isize {
                        if at(yi + r, xi + ii - r)
                            && at(yi + ii - r, xi - r)
                            && at(yi + ii, xi + ii - 2 * r)
                        {
                            result += 1;
                        }
                    }
                }
            }
        }
    }

    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1_1SQAURE: &str = "\
#...#
.....
.....
.....
#...#";

    const EXAMPLE2_1SQAURE: &str = "\
.#..#
.....
.....
.#..#
.....";

    const EXAMPLE3_1SQAURE: &str = "\
.....
.....
.##..
.##..
.....";

    const EXAMPLE4_1SQAURE: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE1_2SQAURE: &str = "\
#..#
.##.
.##.
#..#";

    const EXAMPLE2_2SQAURE: &str = "\
#...#
.....
..#.#
.....
#.#.#";

    const EXAMPLE3_2SQAURE: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const EXAMPLE4_2SQAURE: &str = "\
.##..
.##.#
.....
#.##.
..##.";

    const EXAMPLE1_5SQAURE: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE1_30SQAURE: &str = "\
#####
#####
#####
#####
#####";

    const EXAMPLE1_1SQAURE_P2: &str = "\
#...#
.....
.....
.....
#...#";

    const EXAMPLE2_1SQAURE_P2: &str = "\
.#...
....#
.....
#....
...#.";

    const EXAMPLE3_1SQAURE_P2: &str = "\
..#..
.....
#...#
.....
..#..";

    const EXAMPLE4_1SQAURE_P2: &str = "\
....#..
.......
#......
.......
......#
.......
..#....";

    const EXAMPLE1_6SQAURE_P2: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const EXAMPLE2_6SQAURE_P2: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const EXAMPLE1_5SQAURE_P2: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE1_196SQAURE_P2: &str = "\
#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn part1_example1_1() {
        assert_eq!(part1(EXAMPLE1_1SQAURE), "1");
    }
    #[test]
    fn part1_example2_1() {
        assert_eq!(part1(EXAMPLE2_1SQAURE), "1");
    }
    #[test]
    fn part1_example3_1() {
        assert_eq!(part1(EXAMPLE3_1SQAURE), "1");
    }
    #[test]
    fn part1_example4_1() {
        assert_eq!(part1(EXAMPLE4_1SQAURE), "1");
    }

    #[test]
    fn part1_example1_2() {
        assert_eq!(part1(EXAMPLE1_2SQAURE), "2");
    }
    #[test]
    fn part1_example2_2() {
        assert_eq!(part1(EXAMPLE2_2SQAURE), "2");
    }
    #[test]
    fn part1_example3_2() {
        assert_eq!(part1(EXAMPLE3_2SQAURE), "2");
    }
    #[test]
    fn part1_example4_2() {
        assert_eq!(part1(EXAMPLE4_2SQAURE), "2");
    }

    #[test]
    fn part1_example1_5() {
        assert_eq!(part1(EXAMPLE1_5SQAURE), "5");
    }
    #[test]
    fn part1_example1_30() {
        assert_eq!(part1(EXAMPLE1_30SQAURE), "30");
    }

    #[test]
    fn part2_example1_1() {
        assert_eq!(part2(EXAMPLE1_1SQAURE_P2), "1");
    }
    #[test]
    fn part2_example2_1() {
        assert_eq!(part2(EXAMPLE2_1SQAURE_P2), "1");
    }
    #[test]
    fn part2_example3_1() {
        assert_eq!(part2(EXAMPLE3_1SQAURE_P2), "1");
    }
    #[test]
    fn part2_example4_1() {
        assert_eq!(part2(EXAMPLE4_1SQAURE_P2), "1");
    }

    #[test]
    fn part2_example1_5() {
        assert_eq!(part2(EXAMPLE1_5SQAURE_P2), "5");
    }

    #[test]
    fn part2_example1_6() {
        assert_eq!(part2(EXAMPLE1_6SQAURE_P2), "6");
    }
    #[test]
    fn part2_example2_6() {
        assert_eq!(part2(EXAMPLE2_6SQAURE_P2), "6");
    }

    #[test]
    fn part2_example1_196() {
        assert_eq!(part2(EXAMPLE1_196SQAURE_P2), "196");
    }

    // Once solved, lock in your real answers so refactors can't regress them:
    #[test]
    fn real_input() {
        let input = crate::load_input(3).unwrap();
        assert_eq!(part1(&input), "355");
        assert_eq!(part2(&input), "1573");
    }
}
