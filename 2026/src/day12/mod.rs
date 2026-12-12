use std::cmp::Reverse;
use std::collections::BinaryHeap;

use ahash::{HashMap, HashSet};
use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let mut rooms = Vec::from_fn(256, |_| None::<Room>);
    for chunk in INPUT.split("\n\n\n") {
        let mut chunks = chunk.split("\n\n");

        let mut name = chunks.next().unwrap();
        name = name.strip_circumfix("Room \"", "\":").unwrap();
        assert_eq!(name.len(), 1);
        let name = name.as_bytes()[0];

        let mut room = Room::default();

        for line in chunks.next().unwrap().lines() {
            room.recursive.push(line.as_bytes().to_vec());
        }
        for line in chunks.next().unwrap().lines() {
            let mut row = Vec::with_capacity(line.len());
            for c in line.chars() {
                row.push(c == '.');
            }
            room.mundane.push(row);
        }

        rooms[name as usize] = Some(room);
    }

    let start_room = rooms[b'T' as usize].as_ref().unwrap();
    let room_height = start_room.recursive.len() as i32;
    let room_width = start_room.recursive[0].len() as i32;

    let entrances = DIRS.map(|dir| match dir {
        Direction::Left => (0, room_height / 2),
        Direction::Up => (room_width / 2, 0),
        Direction::Right => (room_width - 1, room_height / 2),
        Direction::Down => (room_width / 2, room_height - 1),
    });

    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    struct PriorityNode {
        guess_cost: Reverse<u32>,
        item: (i32, i32),
    }

    struct Node {
        came_from: Option<(i32, i32)>,
        known_cost: u32,
        guess_cost: u32,
    }

    let mut in_open_set = HashSet::default();
    let mut open_set = BinaryHeap::<PriorityNode>::new();
    let mut nodes = HashMap::<(i32, i32), Node>::default();

    let mut room_distances = [[usize::MAX; 4]; 4];
    for from in DIRS {
        let from_coords = entrances[from as usize];
        for to in DIRS {
            if from == to {
                room_distances[from as usize][to as usize] = 0;
                continue;
            }
            let to_coords = entrances[to as usize];

            let h = |n: (i32, i32)| to_coords.0.abs_diff(n.0) + to_coords.1.abs_diff(n.1);

            in_open_set.insert(from_coords);
            open_set.push(PriorityNode {
                guess_cost: Reverse(h(from_coords)),
                item: from_coords,
            });
            nodes.insert(
                from_coords,
                Node {
                    came_from: None,
                    known_cost: 0,
                    guess_cost: u32::MAX,
                },
            );

            while let Some(current) = open_set.pop() {
                in_open_set.remove(&current.item);
                if current.item == to_coords {
                    break;
                }

                let next_cost = nodes[&current.item].known_cost + 1;
                for dir in DIRS {
                    let (dx, dy) = dir.delta();
                    let (next_x, next_y) = (current.item.0 + dx, current.item.1 + dy);
                    if next_x < 0 || next_y < 0 || next_x >= room_width || next_y >= room_height {
                        continue;
                    }

                    let can_move = start_room.mundane[next_y as usize][next_x as usize];
                    if !can_move {
                        continue;
                    }

                    let next = (next_x, next_y);
                    let node = nodes.entry(next).or_insert(Node {
                        came_from: None,
                        known_cost: u32::MAX,
                        guess_cost: u32::MAX,
                    });
                    if next_cost < node.known_cost {
                        node.came_from = Some(current.item);
                        node.known_cost = next_cost;
                        node.guess_cost = next_cost + h(next);
                        if !in_open_set.insert(next) {
                            open_set.retain(|p| p.item != next);
                        }
                        open_set.push(PriorityNode {
                            guess_cost: Reverse(node.guess_cost),
                            item: next,
                        });
                    }
                }
            }

            if let Some(node) = nodes.get(&to_coords) {
                room_distances[from as usize][to as usize] = node.known_cost as usize;
            }

            in_open_set.clear();
            open_set.clear();
            nodes.clear();
        }
    }

    println!("{room_distances:#?}");

    // Done
    // println!("part1: {result_part1}");
    // println!("part2: {result_part2}");
    Ok(())
}

#[derive(Default)]
struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<bool>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left = 0,
    Up = 1,
    Right = 2,
    Down = 3,
}

impl Direction {
    const fn delta(self) -> (i32, i32) {
        match self {
            Direction::Left => (-1, 0),
            Direction::Up => (0, 1),
            Direction::Right => (1, 0),
            Direction::Down => (0, -1),
        }
    }
}

const DIRS: [Direction; 4] = [
    Direction::Left,
    Direction::Up,
    Direction::Right,
    Direction::Down,
];
