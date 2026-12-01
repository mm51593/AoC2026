use std::{collections::HashMap, io::stdin};

const TOP_FREQ_COUNT: usize = 3;

pub fn solve1() -> i32 {
    let mut inputs = stdin()
        .lines()
        .flatten()
        .filter(|s| !s.is_empty())
        .map(|x| x.trim().parse::<u32>().unwrap())
        .fold(HashMap::<u32, usize>::new(), |mut acc, x| {
            *acc.entry(x).or_default() += 1;
            acc
        })
        .into_iter()
        .collect::<Vec<_>>();

    inputs.sort_unstable_by(|(_, f1), (_, f2)| f2.cmp(f1));

    let result = inputs
        .into_iter()
        .take(TOP_FREQ_COUNT)
        .map(|x| x.0)
        .fold(1, |acc, x| acc * x);

    dbg!("{}", result);
    result.try_into().unwrap()
}

pub fn solve2() -> i32 {
    let mut inputs = stdin()
        .lines()
        .flatten()
        .filter(|s| !s.is_empty())
        .map(|x| x.trim().parse::<u32>().unwrap())
        .fold(HashMap::<u32, usize>::new(), |mut acc, x| {
            *acc.entry(x).or_default() += 1;
            acc
        })
        .into_iter()
        .collect::<Vec<_>>();

    inputs.sort_unstable_by(|(_, f1), (_, f2)| f1.cmp(f2));

    let result = inputs
        .into_iter()
        .take(TOP_FREQ_COUNT)
        .map(|x| x.0)
        .fold(1, |acc, x| acc * x);

    dbg!("{}", result);
    result.try_into().unwrap()
}
