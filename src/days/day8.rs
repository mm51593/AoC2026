/*
--- Day 8: Word Pass ---
This mountain pass is the only entrance to a large underground neutrino collector, and so the Elves made sure to put a dedicated train station here for easy neutrino transportation.

To access the facility, you need to know a special word which acts as the password for the pass. The pass password word used to be too easy to guess, so now the Elves instead generate it anticryptographically from a seed and some parameters (your puzzle input). Once generated, you can pass the pass password word challenge by passing the pass password word to the pass facility warden.

The seed is a small string of letters that act as the starting point for the string extension algorithm. The algorithm lets you generate a much longer string of letters from the seed. The parameters tell you which letters in the much longer string are the actual password.

The algorithm extends the seed into a much longer string over a series of steps. Each step takes the string from the previous step as input and produces a new, longer string. (On step 1, there is no previous step, and so its input is the seed.)

On each step N (starting with N=1), find the N letters that start from the Nth letter in the string, and copy those letters in the reverse order to the end of the string. So, step 1 would use just the first letter of the string, step 2 would use the 2 letters starting with the 2nd letter in the string, step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.

For example, suppose you had the following situation:

Seed: abcde
Password start: 60
Password length: 8
First, use the algorithm to extend the seed until it is long enough to contain the password. In this diagram, ^ points at the letters that are about to be copied, and v points at where those letters ended up (in reverse order) after that step completed:

Step 1:
abcde
^    v
abcdea

Step 2:
abcdea
 ^^   vv
abcdeacb

Step 3:
abcdeacb
  ^^^   vvv
abcdeacbedc

Step 4:
abcdeacbedc
   ^^^^    vvvv
abcdeacbedccaed

Step 5:
abcdeacbedccaed
    ^^^^^      vvvvv
abcdeacbedccaedebcae

Step 6:
abcdeacbedccaedebcae
     ^^^^^^         vvvvvv
abcdeacbedccaedebcaecdebca

Step 7:
abcdeacbedccaedebcaecdebca
      ^^^^^^^             vvvvvvv
abcdeacbedccaedebcaecdebcaaccdebc

Step 8:
abcdeacbedccaedebcaecdebcaaccdebc
       ^^^^^^^^                  vvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb

Step 9:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
        ^^^^^^^^^                        vvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde

Step 10:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
         ^^^^^^^^^^                               vvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd

Step 11:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
          ^^^^^^^^^^^                                       vvvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
Once the string is long enough to contain the password, it can be read from the string based on the "Password start" and "Password length" parameters:

Password starting at 60th letter, 8 letters long:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
                                                           ^^^^^^^^
So, in this example, the password is dceacbed.

Using the seed, password start, and password length given to you by the Elves, what is the password?

Your puzzle answer was nhkbmvwmdwkbmdnh.

The first half of this puzzle is complete! It provides one gold star: *

--- Part Two ---
The pass facility warden says the pass password word does not pass. The Elves look worried for a moment, but then realize they forgot to tell you about a recent change to the security protocol:

You need to add 100000000000000 to the "Password start" value.

So, using the same example as before:

Seed: abcde
Password start: 60
Password length: 8
The actual password start value you would need to use in this example is 100000000000060. After running the string extension algorithm a bit longer, you can find the correct password in the extended string by looking at the 8 letters starting with the 100000000000060th letter: edebcaac.

Add 100000000000000 to your password start. What is the new password?

kwdnhkbmvwnhkbdm (incorrect)
kbmvwnhkbdmvwnhk (incorrect)


Your puzzle answer was bdmvwnhkkwdnhkbm.

Both parts of this puzzle are complete! They provide two gold stars: **

*/ 

use std::io::stdin;

const LENGTH_TO_ADD: usize = 100000000000000;

struct Params {
    seed: String,
    start: usize,
    length: usize,
}

fn read_params() -> Params {
    let lines = stdin()
        .lines()
        .map_while(Result::ok)
        .collect::<Vec<_>>();

    let seed = match lines[0].split_whitespace().collect::<Vec<_>>().as_slice() {
        ["Seed:", s] => *s,
        _ => panic!("Invalid input.")
    }.to_owned();

    let start = match lines[1].split_whitespace().collect::<Vec<_>>().as_slice() {
        ["Password", "start:", n] => n.parse::<usize>().unwrap() - 1,
        _  => panic!("Invalid input.")
    };

    let length = match lines[2].split_whitespace().collect::<Vec<_>>().as_slice() {
        ["Password", "length:", n] => n.parse::<usize>().unwrap(),
        _ => panic!("Invalid input.")
    };

    Params {
        seed,
        start,
        length
    }
}

fn build_sequence_iteratively(seed: String, start: usize, length: usize) -> String {
    // iterative approach is very slow for large sequences, don't even try
    assert!(start < 10_000_000);

    let mut password = seed;
    let mut i = 1;
    while password.len() < start + length + 1 {
        let slice = password[i - 1..i * 2 - 1].chars().rev().collect::<String>();
        password += &slice;
        i += 1;
    }

    let end = start + length;
    let slice = &password.as_str()[start..end];

    slice.to_string()
}

fn generations_for_length(length: usize) -> usize {
    // (-b +- sqrt(b^2 - 4ac)) / 2a
    let a = 1.0;
    let b = 1.0f64;
    let c = -2.0 * length as f64;

    ((-b + (b.powf(2.0) - 4.0 * a * c).sqrt()) / (2.0 * a)).ceil() as usize
}

fn length_for_generations(generations: usize) -> usize {
    // x * (x + 1) / 2
    generations * (generations + 1) / 2
}

fn sequence_at_position(total_position: usize, seq_length: usize, seed: String) -> String {
    // total_position:                            v
    // seq_length:                                ___
    // tail                                          ___
    // |seed|1|_2|__3|___4|____5|_____6|______7|__seq__8|
    // block_upper_bound                                ^
    // block_lower_bound                       ^

    // for short sequences, fallback to iterative approach
    if total_position <= seed.len() {
        return build_sequence_iteratively(seed, total_position, seq_length);
    }
    
    // strip seed 
    let seed_len = seed.len();
    let position = total_position - seed_len;

    // get how many generations were needed to reach the sequence
    // this will be the position of the next recursion
    // almost certain there's an off-by one error somewhere here
    let gen_upper_bound = generations_for_length(position + seq_length);
    let gen_lower_bound = generations_for_length(position);

    // once the sequence spills over multiple blocks, the recursion doesn't help anymore
    // restart the search iteratively from the other direction and meet here
    if gen_upper_bound != gen_lower_bound {
        return build_sequence_iteratively(seed, total_position, seq_length);
    }

    // get distance from seed
    let block_upper_bound = length_for_generations(gen_upper_bound);

    // the sequence is being reversed, so tail becomes offset
    let tail_size = block_upper_bound - (position + seq_length);

    // in the next step of the recursion, we map the current block onto its origin sequence (reversed)
    // the generation number becomes the start of the origin block; shift it by tail
    // this lets us skip massive numbers of generations
    // new total_position:
    //            v
    // |seed|1|_2|__3|___4|____5|_____6|______7|__seq__8|
    sequence_at_position(gen_upper_bound + tail_size - 1, seq_length, seed).chars().rev().collect()
}

pub fn solve1() {
    let params = read_params();
    let res1 = build_sequence_iteratively(params.seed.clone(), params.start, params.length);
    let res2 = sequence_at_position(params.start, params.length, params.seed);

    println!("{res1}\n{res2}");
}

pub fn solve2() {
    let params = read_params();
    let total_length = params.start + LENGTH_TO_ADD;

    let res = sequence_at_position(total_length, params.length, params.seed);

    println!("{res}");
}
