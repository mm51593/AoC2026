/*
--- Day 9: Peaceful Parlor ---
The Elves don't actually need a shipment of anything from this ice cream parlor. They just wanted to stop for ice cream.

You all head inside and start to order when the staff there politely inform you that their soft serve machine is currently broken. Seeing the look of dismay on the Elves' faces, you sigh and ask for a screwdriver.

The inside of the machine is a tangled mess of wires. You locate the mainboard and discover that something has damaged most of the traces! The side with all the components seems fine, so you make a quick sketch of the damaged side (your puzzle input).

The mainboard uses an unusual design; everything is aligned to a grid. Each position on the grid contains one of the following tiles:

# is an obstruction; no traces can pass through this tile.
. is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
| is a vertical trace. It connects to the tiles above and below it.
- is a horizontal trace. It connects to its left and right.
The last four types of tiles are all corner-shaped traces:
F connects to the tile below it and the tile to the right.
7 connects to the tile below it and the tile to the left.
L connects to the tile above it and the tile to the right.
J connects to the tile above it and the tile to the left.
Every tile on this side of the mainboard is supposed to be either an obstruction or a trace; you just need to figure out what the damaged traces are supposed to be. Fortunately, if you can figure out the traces, the ice cream parlor has a PCB printer you can use to make a replacement mainboard.

You aren't sure why, but on this side of the mainboard, traces always seem to connect in exactly two directions. (There are no T-shaped junctions, for example.) With that knowledge, you should be able to work out what some of the damaged traces must be!

For example:

...#..
......
F...F.
L..7..
......
...#..
This mainboard has many damaged traces, but there are a few damaged traces that could only possibly be a single shape. For instance, the top left corner must be an F shape, since there is no trace above it or to its left:

F..#..
......
F...F.
L..7..
......
...#..
Similarly, the damaged trace just left of the topmost obstruction must be a 7 shape, since it can't connect to anything above it, nor can it connect to an obstruction:

F.7#..
......
F...F.
L..7..
......
...#..
Now, there is enough information to deduce the shape of the trace between those two: it must be a - shape, since there are already two adjacent traces connecting to it:

F-7#..
......
F...F.
L..7..
......
...#..
Continuing in this way, deduce the shape of as many of the damaged traces as you can. In this example, you would end up with this:

F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
The Elves are worried about how long the new mainboard will take to print. Each trace requires a different number of microseconds to print:

| takes 2 microseconds to print.
- takes 3 microseconds to print.
F takes 5 microseconds to print.
7 takes 7 microseconds to print.
L takes 11 microseconds to print.
J takes 13 microseconds to print.
However, these are only the base print times; to find the actual print time of a tile, you need to multiply the base print time by the tile's position factor. The position factor starts at 1; it goes up by 1 for each tile between this tile and the top edge of the board, and it goes up by 1000 for each tile between this tile and the left edge of the board.

So, the print time of a tile in the top-left corner would be multiplied by a position factor of 1 (1 + 0 + 0), whereas the print time of a tile in the bottom-right corner of a board which is 26 tiles tall and 3 tiles wide would be multiplied by a position factor of 2026 (1 + 25 + 2000). (If that bottom-right tile were a J shape, it would take a total of 26338 microseconds (13 * 2026) to print that one trace.)

You can estimate how long the new mainboard will take to print by adding up the print time of all of the traces you know about so far. (Don't add any time for obstructions or for damaged traces that you can't deduce the shape of.) In the above example, counting the undamaged traces and the traces that you can deduce must be a specific shape, the total print time would be 290521 microseconds.

This tiny mainboard would take 50104 microseconds to print:

F-7
|#|
L-J
This larger mainboard has a lot of damaged traces:

..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
After deducing the shapes of as many traces as possible, this resulting mainboard would take 1853455 microseconds to print:

F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
Deduce the shapes of as many damaged traces as you can on the soft serve machine's mainboard. How many microseconds would it take to print a partially-repaired mainboard with as many traces as you can deduce?

Your puzzle answer was 7925609561.

The first half of this puzzle is complete! It provides one gold star: *

--- Part Two ---
It still isn't clear where the remaining damaged traces need to go, so you analyze the components on the other side of the mainboard. After some careful scrutiny (and accidentally poking yourself at least once with a particularly sharp bit of wire), you determine that the machine will only function if every trace on the board forms a single connected circuit.

You'll need to deduce the shape of every damaged trace on the board so that all of the traces form a single giant closed loop. Consider again where the first example from above left off:

F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
You can repair the rest of the damaged traces to make a single closed loop like this:

F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
Printing the above mainboard would take 662985 microseconds.

The larger example mainboard from above can be repaired like this:

F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
This larger mainboard would take 2663193 microseconds to print.

Figure out how to fully repair every damaged trace in the soft serve machine's mainboard. How many microseconds would it take to print?

Your puzzle answer was 8668446421.

Both parts of this puzzle are complete! They provide two gold stars: **

 */

use std::{
    collections::VecDeque, fmt::Display, io::{read_to_string, stdin}, ops::{Add, Index, IndexMut, Not}, str::FromStr,
};

#[derive(Clone, Copy)]
enum Dir {
    Left,
    Down,
    Up,
    Right,
}

impl Dir {
    // HJKL order
    pub const ALL: [Self; 4] = [Dir::Left, Dir::Down, Dir::Up, Dir::Right];
    pub fn opposite(self) -> Dir {
        match self {
            Dir::Left => Dir::Right,
            Dir::Down => Dir::Up,
            Dir::Up => Dir::Down,
            Dir::Right => Dir::Left,
        }
    }
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Left => (0, -1),
            Dir::Down => (1, 0),
            Dir::Up => (-1, 0),
            Dir::Right => (0, 1),
        }
    }
}

#[derive(PartialEq, Clone, Copy, Debug)]
struct DirSet(u8);

impl DirSet {
    pub const EMPTY: DirSet = DirSet(0);
    pub fn with(self, d: Dir) -> DirSet {
        DirSet(self.0 | 1 << d as u8)
    }

    pub fn without(self, d: Dir) -> DirSet {
        DirSet(self.0 & !(1 << d as u8))
    }

    pub fn contains(self, d: Dir) -> bool {
        self.0 & 1 << d as u8 != 0
    }

    pub fn len(&self) -> u32 {
        self.0.count_ones()
    }

    pub fn of(dirs: &[Dir]) -> DirSet {
        dirs.iter().fold(DirSet::EMPTY, |set, &d| set.with(d))
    }

    pub fn get_first(&self) -> Option<Dir> {
        self.0
            .highest_one()
            .and_then(|idx| Some(Dir::ALL[idx as usize]))
    }

    pub fn difference(first: DirSet, second: DirSet) -> DirSet {
        DirSet(first.0 & !second.0)
    }
}

impl Not for DirSet {
    type Output = DirSet;

    fn not(self) -> Self::Output {
        DirSet(!self.0)
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
struct Pos {
    row: i32,
    col: i32,
}

impl Add<Dir> for Pos {
    type Output = Pos;

    fn add(self, rhs: Dir) -> Self::Output {
        let (dr, dc) = rhs.delta();
        Pos {
            row: self.row + dr,
            col: self.col + dc,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

#[derive(Debug)]
enum TraceParseErr {
    UnexpectedCharacter,
}

impl Trace {
    pub const SHAPES: [Trace; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::DownRight,
        Self::DownLeft,
        Self::UpRight,
        Self::UpLeft,
    ];

    fn trace_to_time(self) -> u64 {
        match self {
            Trace::Obstruction => 0,
            Trace::Damaged => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::DownRight => 5,
            Trace::DownLeft => 7,
            Trace::UpRight => 11,
            Trace::UpLeft => 13,
        }
    }

    fn dirs(self) -> DirSet {
        use Dir::*;
        match self {
            Trace::Obstruction | Trace::Damaged => DirSet::EMPTY,
            Trace::Vertical => DirSet::of(&[Up, Down]),
            Trace::Horizontal => DirSet::of(&[Left, Right]),
            Trace::DownRight => DirSet::of(&[Down, Right]),
            Trace::DownLeft => DirSet::of(&[Down, Left]),
            Trace::UpRight => DirSet::of(&[Up, Right]),
            Trace::UpLeft => DirSet::of(&[Up, Left]),
        }
    }

    fn from_dirs(dirs: DirSet) -> Option<Self> {
        Self::SHAPES.into_iter().find(|t| t.dirs() == dirs)
    }
}

impl TryFrom<char> for Trace {
    type Error = TraceParseErr;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::DownRight),
            '7' => Ok(Self::DownLeft),
            'L' => Ok(Self::UpRight),
            'J' => Ok(Self::UpLeft),
            _ => Err(TraceParseErr::UnexpectedCharacter),
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Trace::Obstruction => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '│',
            Trace::Horizontal => '─',
            Trace::DownRight => '┌',
            Trace::DownLeft => '┐',
            Trace::UpRight => '└',
            Trace::UpLeft => '┘',
        };

        write!(f, "{}", c)
    }
}

struct Grid<T> {
    height: usize,
    width: usize,
    cells: Vec<T>,
}

#[derive(Debug)]
enum GridError<E> {
    Empty,
    Ragged { line: usize },
    Cell(E),
}

impl<T> Grid<T> {
    fn index_of(&self, p: Pos) -> Option<usize> {
        let r = usize::try_from(p.row).ok()?;
        let c = usize::try_from(p.col).ok()?;
        (r < self.height && c < self.width).then(|| r * self.width + c)
    }

    pub fn get(&self, p: Pos) -> Option<&T> {
        self.index_of(p).map(|idx| &self.cells[idx])
    }

    pub fn get_mut(&mut self, p: Pos) -> Option<&mut T> {
        self.index_of(p).map(|idx| &mut self.cells[idx])
    }

    pub fn rows(&self) -> std::slice::ChunksExact<'_, T> {
        self.cells.chunks_exact(self.width)
    }

    pub fn rows_mut(&mut self) -> std::slice::ChunksExactMut<'_, T> {
        self.cells.chunks_exact_mut(self.width)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Pos, &T)> {
        let w = self.width;
        self.cells.iter().enumerate().map(move |(i, t)| {
            (
                Pos {
                    row: (i / w) as i32,
                    col: (i % w) as i32,
                },
                t,
            )
        })
    }
}

impl<T: TryFrom<char>> FromStr for Grid<T> {
    type Err = GridError<T::Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s.lines().next().ok_or(GridError::Empty)?.chars().count();
        if width == 0 {
            return Err(GridError::Empty);
        }

        let mut cells = Vec::new();
        let mut height = 0;

        for (i, line) in s.lines().enumerate() {
            if line.chars().count() != width {
                return Err(GridError::Ragged { line: i });
            }
            for c in line.chars() {
                cells.push(T::try_from(c).map_err(GridError::Cell)?);
            }
            height += 1;
        }

        Ok(Grid {
            width,
            height,
            cells,
        })
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        self.get_mut(index).unwrap()
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;

    fn index(&self, index: Pos) -> &Self::Output {
        self.get(index).unwrap()
    }
}

impl Grid<Trace> {
    fn trace_at(&self, p: Pos) -> Trace {
        self.get(p).copied().unwrap_or(Trace::Obstruction)
    }

    fn clone(&self) -> Self {
        Self {
            width: self.width,
            height: self.height,
            cells: self.cells.clone(),
        }
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in 0..self.height {
            for j in 0..self.width {
                let pos = Pos {
                    row: i as i32,
                    col: j as i32,
                };
                write!(f, "{}", self.get(pos).unwrap())?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

fn read_input() -> Grid<Trace> {
    read_to_string(stdin()).unwrap().parse().unwrap()
}

fn possible_traces(pos: Pos, grid: &Grid<Trace>) -> Vec<Trace> {
    let Trace::Damaged = grid.trace_at(pos) else {
        return vec![];
    };

    let mut attached = DirSet::EMPTY;
    let mut blocked = DirSet::EMPTY;
    for dir in Dir::ALL {
        let neighbour = grid.trace_at(pos + dir);
        let faces_current = neighbour.dirs().contains(dir.opposite());
        if faces_current {
            attached = attached.with(dir);
        }
        if !faces_current && neighbour != Trace::Damaged {
            blocked = blocked.with(dir);
        }
    }

    Trace::SHAPES
        .iter()
        .copied()
        .filter(|t| {
            DirSet::difference(attached, t.dirs()) == DirSet::EMPTY
                && DirSet::difference(t.dirs(), !blocked) == DirSet::EMPTY
        })
        .collect::<Vec<_>>()
}

fn detect_loop(grid: &Grid<Trace>, initial_pos: Pos, max_len: usize) -> bool {
    let mut current_pos = initial_pos;
    let mut direction_vector: Option<Dir> = None;

    let mut count = 0;
    loop {
        count += 1;
        let cur_trace = grid.trace_at(current_pos);
        if [Trace::Obstruction, Trace::Damaged].contains(&cur_trace) {
            return false;
        }

        let dirs = cur_trace.dirs();

        let next_trace_direction = if let Some(direction_vector) = direction_vector {
            dirs.without(direction_vector.opposite())
        } else {
            dirs
        }
        .get_first()
        .unwrap();

        direction_vector = Some(next_trace_direction);
        current_pos = current_pos + next_trace_direction;
        if current_pos == initial_pos {
            if count == max_len { return false; }
            return true;
        }
    }
}

fn try_resolve_enclave(grid: &mut Grid<Trace>, initial_pos: Pos, deque: &mut VecDeque<Pos>) {
    let Trace::Damaged = grid.trace_at(initial_pos) else {
        return;
    };

    while let Some(current_pos) = deque.pop_front() {
        let possible = possible_traces(current_pos, grid);
        if possible.len() == 1 {
            let new_trace = possible[0];
            grid[current_pos] = new_trace;

            for dir in Dir::ALL {
                let neighbour_pos = current_pos + dir;
                if let Trace::Damaged = grid.trace_at(neighbour_pos) {
                    deque.push_front(neighbour_pos);
                }
            }
        }
    }
}

fn resolve_all_exact(grid: &mut Grid<Trace>) {
    let mut unresolved = grid
        .iter()
        .filter_map(|(p, t)| {
            if let Trace::Damaged = t {
                Some(p)
            } else {
                None
            }
        })
        .collect::<VecDeque<_>>();

    while let Some(pos) = unresolved.pop_front() {
        try_resolve_enclave(grid, pos, &mut unresolved);
    }
}

fn try_search(grid: &mut Grid<Trace>, unresolved: &mut VecDeque<Pos>, max_loop_len: usize) -> bool { 
    while let Some(pos) = unresolved.pop_front() {
        if grid.trace_at(pos) != Trace::Damaged { continue; }

        let possible = possible_traces(pos, grid);
        if possible.len() == 0 { return false; }
        else if possible.len() == 1 {
            grid[pos] = possible[0];
            if detect_loop(grid, pos, max_loop_len) { return false; }
            for dir in Dir::ALL {
                unresolved.push_front(pos + dir);
            }
        }
        else {
            let mut found = false;
            for t in possible {
                let mut grid_copy = grid.clone();
                let mut unresolved_copy = unresolved.clone();

                grid_copy[pos] = t;
                if detect_loop(&grid_copy, pos, max_loop_len) { continue; }
                for dir in Dir::ALL {
                    unresolved_copy.push_front(pos + dir);
                }

                if try_search(&mut grid_copy, &mut unresolved_copy, max_loop_len) {
                    *grid = grid_copy;
                    *unresolved = unresolved_copy;
                    found = true;
                    break;
                }

            }
            if !found { return false; }
        }
    }

    return  true;
}

fn resolve_all_ambiguous(grid: &mut Grid<Trace>) {
    let mut unresolved = grid
        .iter()
        .filter_map(|(p, t)| {
            if let Trace::Damaged = t {
                Some(p)
            } else {
                None
            }
        })
        .collect::<VecDeque<_>>();

    let max_loop_len = grid.iter().filter(|&(_, t)| *t != Trace::Obstruction).count();

    try_search(grid, &mut unresolved, max_loop_len);
}

fn count_time(grid: &Grid<Trace>) -> u64 {
    grid.rows()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(move |(j, trace)| trace.trace_to_time() * (1 + (i as u64) + (j as u64) * 1000))
        })
        .sum()
}

pub fn solve1() {
    let mut grid = read_input();

    resolve_all_exact(&mut grid);

    println!("{grid}");

    let res = count_time(&grid);

    println!("{res}");
}

pub fn solve2() {
    let mut grid = read_input();

    resolve_all_exact(&mut grid);

    println!("{grid}");

    resolve_all_ambiguous(&mut grid);

    println!("{grid}");

    let res = count_time(&grid);

    println!("{res}");
}
