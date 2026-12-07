use std::{collections::{HashSet, VecDeque}, io::stdin, };

/*
--- Day 5: Rhythmic Factory ---
You exit the mountain pass and turn the corner to arrive at some kind of large manufacturing facility. Although the facility produces a vast assortment of useful components, what you're here for today is multiple large tanks of magic smoke.

The Elves don't need any help loading the magic smoke onto the train, so you spend a few minutes exploring the interesting machines in the facility. In one room, a group of Elves is struggling to operate what appears to be a normal microwave.

As you approach, you discover that the Elves are just trying to figure out how to input the appropriate cook time for their lunch. Once you're close enough to read the button labels, you immediately realize the problem: this isn't actually a normal microwave at all. It's a fancy microwave.

Fancy microwaves are similar to normal microwaves. They have a screen which can display digits, and they have buttons that let you input the cook time. However, one important difference is that fancy microwaves have unusual buttons (for optimized product experience ergonomics, apparently).

The screen initially displays the value 0. The available buttons (your puzzle input) might be any of the following, where A and B are placeholders for numbers:

[A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
[*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
[/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
[A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
[oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
[bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
Rather than call you every time they want to cook something in the microwave, the Elves would like to know every number that they can reach with at most three button presses (starting from the screen displaying 0).

For example, suppose the fancy microwave had these buttons:

[9] [*9] [/2] [1->9] [oct] [bksp]
Starting from 0, you could obtain the following numbers with at most three button presses (where each number is followed by an example method to obtain it):

0: (no buttons pushed)
1: [9][oct][bksp]
2: [9][/2][/2]
4: [9][/2]
5: [9][oct][/2]
8: [9][*9][bksp]
9: [9]
11: [9][oct]
13: [9][oct][oct]
36: [9][/2][*9]
40: [9][*9][/2]
49: [9][9][/2]
81: [9][*9]
89: [9][*9][1->9]
99: [9][9]
119: [9][oct][9]
121: [9][*9][oct]
143: [9][9][oct]
729: [9][*9][*9]
819: [9][*9][9]
891: [9][9][*9]
999: [9][9][9]
The sum of all of these numbers (counting each distinct number only once) is 4268.

Considering just the buttons on the Elves' fancy microwave, what is the sum of every number reachable in at most three button presses?

Your puzzle answer was 18997.

The first half of this puzzle is complete! It provides one gold star: *

--- Part Two ---
Sometimes, when their code is compiling, the Elves have time for more than three button presses. They'd like to know every number they can make using the buttons on the fancy microwave.

Of course, even fancy microwaves have limits, regardless of what the fancy salespeople want you to believe. In this case, the fancy microwave's screen can only display at most four digits. As a safety feature, if a button would cause the value displayed by the screen to exceed four digits, that button instead does nothing.

So, if the displayed value were 4096, pushing [*2] would change the value to 8192. However, pushing [*2] while the screen shows 8192 would have no effect, leaving the displayed value as 8192.

Consider the above example again. Starting from 0, you could obtain many different numbers with any number of button presses. The sum of every distinct number you could obtain is 35332647.

What is the sum of every number reachable in any number of button presses?

*/

const BASE_10: u32 = 10;

#[derive(Debug, Clone, Copy)]
struct Digit(u32);

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(Digit),
    Multiply(Digit),
    Divide(Digit),
    Replace(Digit, Digit),
    Oct,
    Bksp,
    Noop,
}

#[derive(Debug)]
enum ParseButtonError {
    MissingBrackets,
    BadLabel,
}

#[derive(Debug, Clone, Copy)]
struct Accumulator(u32);

impl From<()> for ParseButtonError {
    fn from(_: ()) -> Self {
        Self::BadLabel
    }
}

impl TryFrom<&str> for Digit {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let val = value.parse::<u32>().or(Err(()))?;
        if val > 9 {
            Err(())
        } else {
            Ok(Digit(val))
        }
    }
}

impl TryFrom<&str> for Button {
    type Error = ParseButtonError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let stripped = value.strip_prefix("[").and_then(|s| s.strip_suffix("]")).ok_or(ParseButtonError::MissingBrackets)?;

        Ok(match stripped {
            "oct" => Self::Oct,
            "bksp" => Self::Bksp,
            label if let Some(num) = label.strip_prefix("*") => {
                Self::Multiply(Digit::try_from(num)?)
            }
            label if let Some(num) = label.strip_prefix("/") => {
                Self::Divide(Digit::try_from(num)?)
            }
            label if let Some((num_from, num_to)) = label.split_once("->") => {
                let num_from = Digit::try_from(num_from)?;
                let num_to = Digit::try_from(num_to)?;
                Self::Replace(num_from, num_to)
            }
            label => {
                Self::Append(Digit::try_from(label)?)
            }
        })
    }
}

fn read_input() -> Vec<Button> {
    stdin()
        .lines()
        .flatten()
        .map(|line| line
            .split(' ')
            .map(|s| Button::try_from(s).unwrap())
        .collect::<Vec<_>>())
        .nth(0).unwrap()
}

impl Accumulator {
    fn apply(self: &Self, button: &Button) -> Self {
        let Accumulator(current) = self;
        match button {
            Button::Append(Digit(num)) => Accumulator(current * 10 + num),
            Button::Multiply(Digit(num)) => Accumulator(current * num),
            Button::Divide(Digit(num)) => Accumulator(current / num),
            Button::Replace(Digit(num_from), Digit(num_to)) => {
                if *num_from == 0 && *current == 0 {
                    return Accumulator(*num_to);
                }

                let mut current = *current;
                let mut new_number: u32 = 0;
                let mut position: u32 = 0;

                while current > 0 {
                    let mut lsd = current % 10;
                    if lsd == *num_from {
                        lsd = *num_to;
                    }
                    new_number += lsd * BASE_10.pow(position);

                    position += 1;
                    current /= 10;
                }
                Accumulator(new_number)
            },
            Button::Oct => {
                let mut current = *current;
                let mut new_number: u32 = 0;
                let mut position: u32 = 0;

                while current > 0 {
                    let lsd = current % 8;
 
                    new_number += lsd * BASE_10.pow(position);

                    position += 1;
                    current = current / 8;
                }
                Accumulator(new_number)
            },
            Button::Bksp => Accumulator(current / 10),
            Button::Noop => Accumulator(*current),
        }
    }
}

pub fn solve1() -> i32 {
    let mut buttons = read_input();
    buttons.push(Button::Noop);
    let b = &buttons;

    let res = b
        .iter().flat_map(|i| b
            .iter().flat_map(move |j| b
                .iter().map(move |k| [i, j, k])
                .map(|triple| triple
                    .iter().fold(Accumulator(0), |acc, &button| acc.apply(button) ))))
        .map(|Accumulator(x)| x)
        .fold(HashSet::<u32>::new(), |mut acc, x| { acc.insert(x); acc })
        .iter()
        .sum::<u32>();


    dbg!(res);
    res.try_into().unwrap()
}

pub fn solve2() -> i32 {
    let buttons = read_input();
    let mut unique = HashSet::from([0u32]);
    let mut deque = VecDeque::from([Accumulator(0u32)]);

    while let Some(acc) = deque.pop_front() {
        for button in &buttons {
            let Accumulator(next) = acc.apply(button);
            if next < 10000 && unique.insert(next) {
                deque.push_back(Accumulator(next));
            }
        }
    }

    let res = unique.iter().sum::<u32>();
    dbg!(res);
    res.try_into().unwrap()
}
