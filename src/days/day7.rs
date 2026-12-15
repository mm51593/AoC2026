/*
 --- Day 7: Lava Flows ---
The Elves bring the train to a stop at the base of a large volcano. An entire barrel of quantum uncertainty has been buried here under the ash and volcanic rock for security reasons.

For additional security reasons (and definitely not just because the Elf responsible for bringing the shovel forgot to bring the shovel), the Elves didn't bring the shovel.

Fortunately, there is an emergency backup shovel nearby, which can be found by following the very convenient emergency backup shovel location instructions (your puzzle input) that one of the Elves keeps taped to the inside of his hat at all times.

The location instructions describe a set of 2D locations, each named by a unique sequence of capital letters. The locations are described in the following ways:

X is at 123,456 means that location X is at coordinates 123,456.
Y is -2,+8 from X means that location Y's coordinates can be found by starting at location X and then going -2,+8 from there. (So, if X were at 123,456, then Y would be at 121,464.)
Z is between X and Y means that location Z is exactly halfway between locations X and Y. (So, if X were at 123,456 and Y were at 121,464, then Z would be at 122,460.)
For example:

A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
You can find the SHOVEL by following the instructions as necessary:

SHOVEL is between F and C. F is at 9960,13817, but C is unknown.
C is -91,+60 from D, but the location of D is unknown.
D is between E (at 10379,13888) and B (unknown).
B is +17,-161 from A (which is at 10606,13707). So, B must be at 10623,13546.
Now that B and E are known, D must be exactly halfway between them at 10501,13717.
That means C must be at 10410,13777 (-91,+60 from D).
Since SHOVEL is exactly halfway between F (9960,13817) and C, SHOVEL must be at 10185,13797.
So, in this example, the SHOVEL is at 10185,13797.

As he hands you the document from the inside of his hat, the Elf warns you to be careful; there are a lot of extra unrelated instructions in there for non-shovel things. What are the coordinates of the SHOVEL?

Your puzzle answer was 19882,18885.

The first half of this puzzle is complete! It provides one gold star: *

--- Part Two ---
The Elves excitedly locate the shovel under a pile of excellent metamorphic rocks! Unfortunately, there's another problem.

As an even further layer of security, the Elves also don't actually know where the barrel of quantum uncertainty was buried.

Fortunately, the Elf who gave you the instructions remembers one important detail: they buried it under a giant X.

Check your location instructions again. What are the coordinates of the X?

 */

use std::{
    collections::{HashMap, HashSet, VecDeque}, fmt::Display, io::stdin, num::ParseIntError, ops::{Add, Div, Mul, Neg, Sub}, str::FromStr,
};

use crate::days::day7::LocationState::Unknown;

const TARGET_NAME: &str = "SHOVEL";

#[derive(Debug, Clone, Copy)]
struct Pos(i32, i32);

struct Location(String, LocationType);

#[derive(Debug)]
enum LocationType {
    Absolute { loc: Pos },
    Relative { origin: String, offset: Pos },
    Between { a: String, b: String },
    Linear { first: String, second: String },
}

#[derive(Debug)]
enum LocationParsingError {
    InvalidFormat,
    NotAnInt(ParseIntError),
}

enum LocationState {
    Known(Pos),
    InProgress,
    Unknown,
}

impl Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.0, self.1)
    }
}

impl From<ParseIntError> for LocationParsingError {
    fn from(value: ParseIntError) -> Self {
        Self::NotAnInt(value)
    }
}

impl Add for Pos {
    type Output = Pos;

    fn add(self, rhs: Self) -> Self::Output {
        Pos(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for Pos {
    type Output = Pos;

    fn sub(self, rhs: Self) -> Self::Output {
        Pos(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Mul<i32> for Pos {
    type Output = Pos;

    fn mul(self, rhs: i32) -> Self::Output {
        Pos(self.0 * rhs, self.1 * rhs)
    }
}

impl Div<i32> for Pos {
    type Output = Pos;

    fn div(self, rhs: i32) -> Self::Output {
        Pos(self.0 / rhs, self.1 / rhs)
    }
}

impl Neg for Pos {
    type Output = Pos;

    fn neg(self) -> Self::Output {
        self * -1
    }
}

impl FromStr for Pos {
    type Err = LocationParsingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s_string = s;
        let words = s_string.split_once(',');
        match words {
            Some((x, y)) => Ok(Pos(x.parse()?, y.parse()?)),
            _ => Err(LocationParsingError::InvalidFormat),
        }
    }
}

impl FromStr for Location {
    type Err = LocationParsingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let words = s.split_whitespace().collect::<Vec<_>>();
        let (name, loc_type) = match words.as_slice() {
            [name, "is", "at", pos] => (name, LocationType::Absolute { loc: pos.parse()? }),
            [name, "is", pos, "from", origin] => (
                name,
                LocationType::Relative {
                    origin: origin.to_string(),
                    offset: pos.parse()?,
                },
            ),
            [name, "is", "between", a, "and", b] => (
                name,
                LocationType::Between {
                    a: a.to_string(),
                    b: b.to_string(),
                },
            ),
            _ => return Err(LocationParsingError::InvalidFormat),
        };

        Ok(Location(name.to_string(), loc_type))
    }
}

impl Location {
    fn expand(self) -> Vec<Self> {
        let Location(name, loc_type) = &self;
        let mut out = match &loc_type {
            LocationType::Absolute { .. } => vec![],
            LocationType::Relative { origin, offset } => vec![Location(
                origin.to_string(),
                LocationType::Relative {
                    origin: name.clone(),
                    offset: *offset * -1,
                },
            )],
            LocationType::Between { a, b } => vec![
                Location(
                    a.clone(),
                    LocationType::Linear {
                        first: b.clone(),
                        second: name.clone(),
                    },
                ),
                Location(
                    b.clone(),
                    LocationType::Linear {
                        first: a.clone(),
                        second: name.clone(),
                    },
                ),
            ],
            LocationType::Linear { first, second } => vec![
                Location(
                    first.clone(),
                    LocationType::Linear {
                        first: name.clone(),
                        second: second.clone(),
                    },
                ),
                Location(
                    second.clone(),
                    LocationType::Between {
                        a: first.clone(),
                        b: name.clone(),
                    },
                ),
            ],
        };

        out.push(self);
        out
    }
}

fn read_input() -> HashMap<String, Vec<LocationType>> {
    stdin()
        .lines()
        .map_while(Result::ok)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let loc = line.parse::<Location>().unwrap();
            loc.expand()
        })
        .flatten()
        .fold(HashMap::<String, Vec<LocationType>>::new(), |mut acc, x| {
            let Location(name, loc) = x;
            (*acc.entry(name).or_default()).push(loc);
            acc
        })
}

fn push_if_unresolved<'a>(target: &'a String, deque: &mut VecDeque<&'a String>, resolved: &HashMap<&String, Pos>) {
    if !resolved.contains_key(target) {
        deque.push_back(target);
    }
}

fn get_position_for<'a>(map: &'a HashMap<String, Vec<LocationType>>, target: &'a String, resolved: &mut HashMap<&'a String, Pos>) -> Option<Pos> {
    *resolved = map.iter().flat_map(|(name, clues)| {
        clues.iter().find_map(|loc| {
            match loc {
                LocationType::Absolute { loc } => Some((name, *loc)),
                _ => None,
            }
        })
    }).collect::<HashMap<_, _>>();

    let mut deque = resolved.iter().map(|(&name, _)| name).collect::<VecDeque<_>>();
    while let Some(current) = deque.pop_front() {
        println!("{current}");
        if !resolved.contains_key(current) {
            for clue in &map[current] {
                match clue {
                    LocationType::Relative { origin, offset } => {
                        if let Some(origin) = resolved.get(origin)  {
                            resolved.insert(current, *origin + *offset);
                            break;
                        }
                    },
                    LocationType::Between { a, b } => {
                        if let Some(a) = resolved.get(a) &&
                            let Some(b) = resolved.get(b) {
                                resolved.insert(current, (*a + *b) / 2);
                                break;
                        }
                    },
                    LocationType::Linear { first, second } => {
                        if let Some(first) = resolved.get(first) &&
                            let Some(second) = resolved.get(second) {
                                resolved.insert(current, *second * 2 - *first);
                                break;
                        }
                    },
                    _ => ()
                }
            } 
        }

        if let Some(current_pos) = resolved.get(current) {
            if current == target {
                return Some(*current_pos);
            }
            for dependency in &map[current]  {
                match dependency {
                    LocationType::Relative { origin, offset: _ } => push_if_unresolved(origin, &mut deque, &resolved),
                    LocationType::Between { a, b } => {
                        push_if_unresolved(a, &mut deque, &resolved);
                        push_if_unresolved(b, &mut deque, &resolved);
                    },
                    LocationType::Linear { first, second } => {
                        push_if_unresolved(first, &mut deque, &resolved);
                        push_if_unresolved(second, &mut deque, &resolved);
                    },
                    _ => (),
                }
            }
        }
    }

    None
}

pub fn solve1() -> (i32, i32) {
    let points = read_input();
    let res = get_position_for(&points, &TARGET_NAME.to_string(), &mut HashMap::new()).unwrap();
    println!("{}", res);

    (res.0, res.1)
}

pub fn solve2() -> (i32, i32) {
    let points = read_input();

    let mut resolved = HashMap::<&String, Pos>::new();
    let target = String::from("");
    let res = get_position_for(&points, &target, &mut resolved);

    let x_min = resolved.values().map(|Pos(x, _)| x).min().unwrap();
    let x_max = resolved.values().map(|Pos(x, _)| x).max().unwrap();
    let y_min = resolved.values().map(|Pos(_, y)| y).min().unwrap();
    let y_max = resolved.values().map(|Pos(_, y)| y).max().unwrap();
    println!("{} {} {} {}", x_min, x_max, y_min, y_max);

    todo!()
}
