use std::{cmp::min, io::stdin};

/*
The map is a grid where each position either contains a tree (#) or just ground (.). Your job is to count the number of times that four trees occur exactly at the four corners of a grid-aligned square.

For example, each of these small maps contains one square:

#...#
.....
.....
.....
#...#
.#..#
.....
.....
.#..#
.....
.....
.....
.##..
.##..
.....
#.###
.##.#
##.##
.#.#.
.##.#
These maps each contain two squares:

#..#
.##.
.##.
#..#
#...#
.....
..#.#
.....
#.#.#
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
.##..
.##.#
.....
#.##.
..##.
This map contains 5 squares (four small and one large):

#.#.#
.....
#.#.#
.....
#.#.#
This map contains 30 squares:

#####
#####
#####
#####
#####
Analyze your map of all the trees in the area. How many squares does the map contain?

--- Part Two ---
As you're finishing your analysis, one of the Elves points out that the local afforestation protocols don't actually require that the trees be planted in a grid-aligned way. The resulting squares might be rotated!

Your job is once again to count squares, but now, you'll need to include squares at any rotation. For example, these maps each contain one square:

#...#
.....
.....
.....
#...#
.#...
....#
.....
#....
...#.
..#..
.....
#...#
.....
..#..
....#..
.......
#......
.......
......#
.......
..#....
These maps each contain 6 squares (four small squares, a medium square, and a large square):

#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
This map contains 5 squares:

#.###
.##.#
##.##
.#.#.
.##.#
This map contains 196 squares:

#######
#######
#######
#######
#######
#######
#######
Analyze your map again. Allowing for rotated squares, how many squares does the map contain?
*/

#[derive(Debug, Eq, PartialEq)]
enum TileType {
    Ground,
    Tree,
}

impl From<char> for TileType {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Ground,
            '#' => Self::Tree,
            _ => unreachable!(),
        }
    }
}

fn read_grid() -> Vec<Vec<TileType>> {
    stdin()
        .lines()
        .map_while(Result::ok)
        .filter(|s| s.len() != 0)
        .map(|l| l
            .chars()
            .map(|c| TileType::from(c))
            .collect::<Vec<_>>()
        )
        .collect::<Vec<_>>()
}

pub fn solve1() -> i32 {
    let grid = read_grid();

    let height = grid.len();
    let width = grid[0].len();

    let is_tree = |row: usize, col: usize| {
        grid.get(row).and_then(|r| r.get(col)) == Some(&TileType::Tree)
    };


    let mut count = 0;
    for row in 0..height {
        for col in 0..width {
            if !is_tree(row, col) {
                continue;
            }
            let max_distance = min(height - row, width - col);

            count += (1..max_distance)
                .filter(|k| is_tree(row + k, col) && is_tree(row, col + k) && is_tree(row + k, col + k)).count() as i32;
        }
    }

    dbg!(count);
    count
}

pub fn solve2() -> i32 {
    let grid = read_grid();

    let height = i32::try_from(grid.len()).unwrap();
    let width = i32::try_from(grid[0].len()).unwrap();

    let is_tree = |row: i32, col: i32| {
        let (Ok(r), Ok(c)) = (usize::try_from(row), usize::try_from(col)) else {
            return false;
        };
        grid.get(r).and_then(|line| line.get(c)) == Some(&TileType::Tree)
    };


    let mut count = 0;
    for row in 0..height {
        for col in 0..width {
            if !is_tree(row.into(), col.into()) {
                continue;
            }
            let max_height_dist = height - row;
            let max_width_dist = width - col;

            count += (0..max_height_dist).flat_map(|x| (1..max_width_dist).map(move |y| (x, y)))//.filter(|&t| t != (0, 0) )
                .filter(|&(k, l)| is_tree(row + k, col + l) && is_tree(row + k + l, col + l - k) && is_tree(row + l, col - k)).count() as i32;
        }
    }

    dbg!(count);
    count
}
