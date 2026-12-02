use std::{cmp::Ordering, collections::HashMap, io::stdin};

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum Colour {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl From<char> for Colour {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => unreachable!(),
        }
    }
}

fn distance(start: &Colour, end: &Colour) -> u32 {
    let i_start = *start as isize;
    let i_end = *end as isize;

    let diff = i_end - i_start;
    if diff == 0 { 6 } else { (diff as i32).rem_euclid(6) as u32 }
}

pub fn solve1() -> i32 {
    let res = stdin()
        .lines()
        .take(1)
        .flatten()
        .filter(|x| !String::is_empty(x))
        .flat_map(|x| x.chars().map(Colour::from).collect::<Vec<_>>())
        .fold((0, Colour::Red), |(dist, cur_colour), new_colour| {
            (dist + distance(&cur_colour, &new_colour), new_colour)
            
        }).0;
    
    res.try_into().unwrap()
}

pub fn solve2() -> i32 {
    let inputs = stdin()
        .lines()
        .take(1)
        .flatten()
        .filter(|x| !String::is_empty(x))
        .flat_map(|x| x.chars().map(Colour::from).collect::<Vec<_>>())
        .fold(HashMap::<Colour, u32>::new(), |mut acc, x| {
            *acc.entry(x).or_default() += 1;
            acc
        });

    let res = [Colour::Red, Colour::Violet, Colour::Blue, Colour::Green, Colour::Yellow, Colour::Orange].iter()
        .fold((0 as u32, Colour::Red), |(dist, cur_colour), new_colour| {
            dbg!(dist, cur_colour);
            match inputs.get(new_colour) {
                Some(n) => (dist + distance(&cur_colour, new_colour) + (n - 1) * 6, *new_colour),
                None => (dist, cur_colour),
            }
        }).0;

    res.try_into().unwrap()
}
