use std::cmp::Reverse;
use std::collections::BinaryHeap;

use ahash::HashMap;
use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let mut rooms = HashMap::default();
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

        rooms.insert(name, room);
    }

    let start_room = &rooms[&b'T'];
    let room_height = start_room.recursive.len() as i32;
    let room_width = start_room.recursive[0].len() as i32;

    let entrances = DIRS.map(|dir| match dir {
        Direction::Left => (0, room_height / 2),
        Direction::Up => (room_width / 2, 0),
        Direction::Right => (room_width - 1, room_height / 2),
        Direction::Down => (room_width / 2, room_height - 1),
    });

    let mut cell_distances = Vec::new();
    let mut queue = BinaryHeap::new();

    let mut layers = Vec::new();

    {
        let mut layer0 = HashMap::default();
        for (name, room) in &rooms {
            let distances = reduce_room(
                room_width,
                room_height,
                &entrances,
                &mut queue,
                &mut cell_distances,
                |(x, y), _| {
                    if room.mundane[y as usize][x as usize] {
                        [0; 4]
                    } else {
                        [usize::MAX; 4]
                    }
                },
            );
            layer0.insert(*name, distances);
        }
        layers.push(layer0);
    }

    for _ in 0..8 {
        let prev_layer = layers.last().unwrap();

        let mut layer = HashMap::default();
        for (name, room) in &rooms {
            let distances = reduce_room(
                room_width,
                room_height,
                &entrances,
                &mut queue,
                &mut cell_distances,
                |coords, dir| {
                    let name = room.recursive[coords.1 as usize][coords.0 as usize];
                    prev_layer[&name][dir as usize]
                },
            );
            layer.insert(*name, distances);
        }
        layers.push(layer);
    }

    // Part 1
    let last_layer = layers.last().unwrap();
    let final_distances = reduce_room(
        room_width,
        room_height,
        &entrances,
        &mut queue,
        &mut cell_distances,
        |coords, dir| {
            let name = start_room.recursive[coords.1 as usize][coords.0 as usize];
            last_layer[&name][dir as usize]
        },
    );

    let result_part1 = final_distances[Direction::Left as usize][Direction::Right as usize];

    // Done
    println!("part1: {result_part1}");
    Ok(())
}

fn reduce_room<F>(
    room_width: i32,
    room_height: i32,
    entrances: &[Vec2; 4],
    queue: &mut BinaryHeap<Reverse<(usize, Vec2, Direction)>>,
    cell_distances: &mut Vec<[usize; 4]>,
    get_distances: F,
) -> [[usize; 4]; 4]
where
    F: Fn(Vec2, Direction) -> [usize; 4],
{
    let mut result = [[usize::MAX; 4]; 4];

    let cell_index = |(x, y): Vec2| (y * room_width + x) as usize;

    for from in DIRS {
        cell_distances.clear();
        cell_distances.resize((room_width * room_height) as usize, [usize::MAX; 4]);
        queue.clear();

        let start = entrances[from as usize];

        cell_distances[cell_index(start)][from as usize] = 0;
        queue.push(Reverse((0usize, start, from)));

        while let Some(Reverse((cost, coords, incoming))) = queue.pop() {
            if cost != cell_distances[cell_index(coords)][incoming as usize] {
                continue;
            }

            let exits = get_distances(coords, incoming);
            for outgoing in DIRS {
                let diff = exits[outgoing as usize];
                if diff == usize::MAX {
                    continue;
                }

                let exit_cost = cost + diff;
                if coords == entrances[outgoing as usize] {
                    let dst = &mut result[from as usize][outgoing as usize];
                    *dst = (*dst).min(exit_cost);
                }

                let next = outgoing.apply(coords);
                if next.0 < 0 || next.1 < 0 || next.0 >= room_width || next.1 >= room_height {
                    continue;
                }

                let next_incoming = outgoing.invert();
                let next_cost = exit_cost + 1;

                let dst = &mut cell_distances[cell_index(next)][next_incoming as usize];
                if next_cost < *dst {
                    *dst = next_cost;
                    queue.push(Reverse((next_cost, next, next_incoming)));
                }
            }
        }
    }

    result
}

#[derive(Default)]
struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<bool>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Direction {
    Left = 0,
    Up = 1,
    Right = 2,
    Down = 3,
}

impl Direction {
    const fn invert(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
        }
    }

    const fn delta(self) -> Vec2 {
        match self {
            Self::Left => (-1, 0),
            Self::Up => (0, -1),
            Self::Right => (1, 0),
            Self::Down => (0, 1),
        }
    }

    const fn apply(self, (x, y): Vec2) -> Vec2 {
        let (dx, dy) = self.delta();
        (x + dx, y + dy)
    }
}

const DIRS: [Direction; 4] = [
    Direction::Left,
    Direction::Up,
    Direction::Right,
    Direction::Down,
];

type Vec2 = (i32, i32);
