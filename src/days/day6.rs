use std::{
    collections::{HashMap, HashSet},
    io::stdin,
    num::ParseIntError,
};

/*
--- Day 6: Obscured Airfield ---
Visibility from the storms is so bad that you don't even notice the towering control tower until you're almost right next to it. Although there haven't been any planes in or out recently, an entire delivery of pixie dust is still here from one of the last planes that made it in. Since it's not a very safe substance to handle, the Elves shoo you away while they transfer it to the train.

Because no planes are flying, the airfield staff are taking this opportunity to install a completely new airfield lighting system. The lighting system is a large, square grid of lights; each light is connected to the orthogonally (not diagonally) adjacent lights by wires.

There's just one problem: the lighting system is currently all tangled up, and the Elves are having trouble untangling it. Fortunately, it comes with an instruction manual (your puzzle input) which describes which lights are connected to which other lights.

For example, suppose you had the following instruction manual:

7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
Each line of text contains the ID of a light, a dash, and then a comma-separated list of other light IDs that the first light is connected to. So, the line 7-8 means "light 7 is connected to light 8", while the line 5-7,6,2 means "light 5 is connected to light 7, light 6, and light 2" (but says nothing about whether lights 7, 6, or 2 are connected with each other). Connections aren't directional; 1-2 means the same thing as 2-1.

Visually, the above example unfolds into the following shape:

4--9--2
|  |  |
1--6--5
|  |  |
3--8--7
To begin, the Elves would like to know the ID of the light which is exactly in the middle of the grid. In the above example, the ID of the light in the middle of the grid is 6.

Analyze the wire connections described in the instruction manual. What is the ID of the light which is exactly in the middle of the grid?

Your puzzle answer was 1655.

The first half of this puzzle is complete! It provides one gold star: *

--- Part Two ---
Based on your analysis, the Elves start to untangle the giant grid of lights and wires. Directly connected lights are all the same distance apart, and the wires neatly form squares with lights at the corners. However, they quickly realize a new problem: they don't know the correct orientation for the grid!

Fortunately, the lighting system also comes with a method that can be used to set up the grid in exactly the correct orientation by putting the lights with IDs 1, 2, and 3 at specific coordinates:

The light with ID 1 goes at coordinates 47,30.
The light with ID 2 goes at coordinates 29,59.
The light with ID 3 goes at coordinates 56,35.
After flipping and rotating the grid appropriately to line up those lights at the necessary positions, the lighting system is correctly oriented.

In the above example, if you were to instead place the light with ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID 3 at 12,20, then the light with ID 7 would end up at coordinates 12,22. (This example uses much smaller coordinates for light IDs 1, 2, and 3 because it unfolds into a much smaller shape than your actual input. Your actual input should use the three coordinates in the list above.)

Once the lighting system is correctly positioned, what are the coordinates of the light with ID 2026?


 */

const MAX_NEIGHBOURS: usize = 4;
const ANCHORS: [(u32, Pos); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
// const ANCHORS: [(u32, Pos); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
const RES_ID: u32 = 2026;
// const RES_ID: u32 = 7;

#[derive(Default, Clone, Copy)]
struct Node {
    id: u32,
    neighbours: Neighbours,
}

#[derive(Default, Clone, Copy, Debug)]
struct Neighbours {
    array: [u32; MAX_NEIGHBOURS],
    len: usize,
}

#[derive(Debug)]
enum NodeParseError {
    NoDash,
    NaN,
}

type Pos = (i32, i32);

impl From<ParseIntError> for NodeParseError {
    fn from(_: ParseIntError) -> Self {
        Self::NaN
    }
}

impl From<()> for NodeParseError {
    fn from(_: ()) -> Self {
        Self::NaN
    }
}

impl TryFrom<String> for Node {
    type Error = NodeParseError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let (node, neigh) = value.split_once("-").ok_or(NodeParseError::NoDash)?;
        let mut node = Node {
            id: node.parse()?,
            neighbours: Neighbours {
                len: 0,
                array: [0u32; 4],
            },
        };

        for n in neigh.split(",") {
            node.neighbours.push(n.parse()?)?;
        }
        Ok(node)
    }
}

impl Neighbours {
    fn push(&mut self, id: u32) -> Result<(), ()> {
        if self.len < 4 {
            self.array[self.len as usize] = id;
            self.len += 1;
            Ok(())
        } else {
            Err(())
        }
    }

    fn pop(&mut self, idx: usize) -> Result<u32, ()> {
        if idx < self.len as usize {
            let ret = self.array[idx];
            for i in idx..MAX_NEIGHBOURS - 1 {
                self.array[i] = self.array[i + 1];
            }
            self.len -= 1;
            Ok(ret)
        } else {
            Err(())
        }
    }

    fn ids(&self) -> &[u32] {
        &self.array[..self.len]
    }
}

fn insert_neighbour(map: &mut HashMap<u32, Neighbours>, to_add: &Node) {
    let entry = map.entry(to_add.id).or_default();
    for i in 0..to_add.neighbours.len {
        entry.push(to_add.neighbours.array[i]).unwrap();
    }

    for i in 0..to_add.neighbours.len {
        let other_entry = map.entry(to_add.neighbours.array[i]).or_default();
        other_entry.push(to_add.id).unwrap();
    }
}

fn remove_neighbour(map: &mut HashMap<u32, Neighbours>, to_remove: u32) -> Neighbours {
    let entry = map.get_mut(&to_remove).unwrap();
    let entry_array = entry.array.clone();

    for i in 0..entry.len {
        let other_entry = map.get_mut(&entry_array[i]).unwrap();
        for j in 0..other_entry.len {
            if other_entry.array[j] == to_remove {
                other_entry.pop(j.try_into().unwrap()).unwrap();
                break;
            }
        }
    }
    map.remove(&to_remove).unwrap()
}

fn read_input() -> HashMap<u32, Neighbours> {
    stdin()
        .lines()
        .map_while(Result::ok)
        .filter(|line| line.len() > 0)
        .map(|line| Node::try_from(line).unwrap())
        .fold(HashMap::<u32, Neighbours>::new(), |mut acc, node| {
            insert_neighbour(&mut acc, &node);
            acc
        })
}

fn peel_edges(map: &mut HashMap<u32, Neighbours>) {
    let edges = map
        .iter()
        .filter(|(_, n)| n.len < 4)
        .map(|(&id, _)| id)
        .collect::<Vec<_>>();

    for id in edges {
        remove_neighbour(map, id);
    }
}

fn places_nodes_in_grid(map: HashMap<u32, Neighbours>) -> HashMap<u32, Pos> {
    let corner = *map.iter().filter(|(_, n)| n.len == 2).next().unwrap().0;

    let mut row = vec![corner];
    loop {
        let cur = *row.last().unwrap();
        if cur != corner && map[&cur].len < 3 {
            break;
        }
        let prev = row.len().checked_sub(2).map(|i| row[i]);
        let next = map[&cur].ids().iter().find(|&n| {
            if map[&n].len == MAX_NEIGHBOURS {
                false
            } else if let Some(visited) = prev
                && *n == visited
            {
                false
            } else {
                true
            }
        });

        if let Some(next) = next {
            row.push(*next);
        } else {
            break;
        }
    }

    let mut visited = row.iter().copied().collect::<HashSet<_>>();
    let mut grid = vec![row];

    loop {
        let last_row = grid.last().unwrap();
        let next_row = last_row.iter().map(|id| {
            map[id]
                .ids()
                .iter()
                .filter(|&n| !visited.contains(n))
                .copied()
                .next()
                .and_then(|n| { visited.insert(n); Some(n) })
        })
        .collect::<Option<Vec<_>>>();

        let Some(next_row) = next_row else { break };
        grid.push(next_row);
    }

    grid.iter().enumerate().flat_map(|(i, row)| {
        row.iter().enumerate().map(move |(j, &point)| {
            (point, (i32::try_from(i).unwrap(), i32::try_from(j).unwrap()))
        })
    }).fold(HashMap::<u32, Pos>::new(), |mut acc, x|
    {
        acc.insert(x.0, x.1);
        acc
    })
}

fn orientate(p: Pos, swap: bool, dx: i32, dy: i32) -> (i32, i32) {
    let p = if swap { (p.1, p.0) } else { p };
    (p.0 * dx, p.1 * dy)
}

fn find_orientation(points: &HashMap<u32, Pos>) -> impl FnOnce((i32, i32)) -> (i32, i32) {
    for swap in [false,  true] {
        for dx  in [1, -1] {
            for dy in [1, -1] {
                let (first_id, first_target) = ANCHORS[0];
                let pos = orientate(points[&first_id], swap, dx, dy);
                let offset = (first_target.0 - pos.0, first_target.1 - pos.1);

                let transform = move |q: Pos| {
                    let q = orientate(q, swap, dx, dy);
                    (q.0 + offset.0, q.1 + offset.1)
                };

                if ANCHORS.iter().all(|(id, p)| {
                    transform(points[id]) == *p
                }) {
                    return transform;
                }
            }
        }
    }

    panic!("No orientation found");
}

pub fn solve1() -> i32 {
    let mut node_map = read_input();

    while node_map.len() > 1 {
        peel_edges(&mut node_map);
    }

    let res = node_map.iter().next().unwrap();
    dbg!(res.0);
    (*res.0).try_into().unwrap()
}

pub fn solve2() -> Pos {
    let node_map = read_input();
    let positions = places_nodes_in_grid(node_map);

    let transform = find_orientation(&positions);
    let res = transform(positions[&RES_ID]);

    println!("{},{}", res.0, res.1);
    
    res
}
