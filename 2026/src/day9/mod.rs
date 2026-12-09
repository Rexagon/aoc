use std::cell::Cell;

use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let oob = &Slot::new(Item::Obstruction);

    let mut grid = Vec::new();
    let mut grid_width = 0usize;
    for line in INPUT.lines() {
        let mut items = Vec::with_capacity(line.len());
        for char in line.chars() {
            items.push(Slot::new(match char {
                '#' => Item::Obstruction,
                '.' => Item::Damaged,
                '|' => Item::Vertical,
                '-' => Item::Horizontal,
                'F' => Item::DownRight,
                '7' => Item::DownLeft,
                'L' => Item::UpRight,
                'J' => Item::UpLeft,
                _ => unreachable!(),
            }));
        }
        assert!(grid_width == 0 || grid_width == items.len());
        grid_width = items.len();

        let y = grid.len();
        for (x, slot) in items.iter_mut().enumerate() {
            slot.position = (y as u32, x as u32);
            slot.parent.set(slot.position);
        }

        grid.push(items);
    }

    init_sets(&grid, oob);

    fill_traces(&mut grid, oob, false);
    let result_part1 = compute_cost(&grid);

    fill_traces(&mut grid, oob, true);
    let result_part2 = compute_cost(&grid);

    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}

fn init_sets(grid: &Grid, oob: &Slot) {
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let this = &grid[y][x];
            if !this.item.is_trace() {
                continue;
            }

            let neighbours = get_neighbours(grid, oob, y, x);
            if let Some((&a, &b)) = neighbours.select_connections(this.item) {
                union_sets(&grid, this, a);
                union_sets(&grid, this, b);
            }
        }
    }
}

fn fill_traces(grid: &mut Grid, oob: &Slot, use_sets: bool) {
    loop {
        let mut changed = false;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                let this = &grid[y][x];
                if this.item != Item::Damaged {
                    continue;
                }
                let this_root = find_root(&grid, this);

                const B: u8 = 0; // obstruction this way
                const T: u8 = 1; // undamaged trace connection here
                const D: u8 = 2; // damaged trace
                const S: u8 = 3; // damaged trace from the same set

                let neighbours = get_neighbours(&grid, oob, y, x);
                let connections =
                    neighbours.map_relative(|slot, dir| match slot.item.has_connection(dir) {
                        Some(false) => B,
                        Some(true) => T,
                        None => {
                            if use_sets && this_root.position == find_root(&grid, slot).position {
                                S
                            } else {
                                D
                            }
                        }
                    });

                let new_item = match (
                    connections.left,
                    connections.right,
                    connections.up,
                    connections.down,
                ) {
                    // Either direct undamaged connections or trace can be extended whithin the same set.
                    (T, T, _, _) | (T, S, B | S, B | S) | (S, T, B | S, B | S) => Item::Horizontal,
                    (_, _, T, T) | (B | S, B | S, T, S) | (B | S, B | S, S, T) => Item::Vertical,

                    (T, _, T, _) | (D | T | S, B | S, D | T | S, B | S) => Item::UpLeft,
                    (_, T, T, _) | (B | S, D | T | S, D | T | S, B | S) => Item::UpRight,
                    (T, _, _, T) | (D | T | S, B | S, B | S, D | T | S) => Item::DownLeft,
                    (_, T, _, T) | (B | S, D | T | S, B | S, D | T | S) => Item::DownRight,

                    // No traces so just try to connect same sets or non-blocked spaces.
                    (_, _, B | S, B | S) => Item::Horizontal,
                    (B | S, B | S, _, _) => Item::Vertical,

                    _ => continue,
                };

                let (a, b) = neighbours.select_connections(new_item).unwrap();
                assert!(!matches!(a.item, Item::Obstruction));
                assert!(!matches!(b.item, Item::Obstruction));

                union_sets(&grid, this, a);
                union_sets(&grid, this, b);

                grid[y][x].item = new_item;
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }
}

fn compute_cost(grid: &Grid) -> usize {
    let mut total = 0usize;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            total += grid[y][x].item.base_print_time() * (1 + y + x * 1000);
        }
    }
    total
}

fn get_neighbours<'a>(grid: &'a Grid, oob: &'a Slot, y: usize, x: usize) -> Positional<&'a Slot> {
    Positional {
        left: if x == 0 { oob } else { &grid[y][x - 1] },
        right: if x + 1 >= grid[0].len() {
            oob
        } else {
            &grid[y][x + 1]
        },
        up: if y == 0 { oob } else { &grid[y - 1][x] },
        down: if y + 1 >= grid.len() {
            oob
        } else {
            &grid[y + 1][x]
        },
    }
}

fn find_root<'a>(grid: &'a Grid, mut slot: &'a Slot) -> &'a Slot {
    while slot.parent.get() != slot.position {
        let parent_position = slot.parent.get();
        let parent_slot = &grid[parent_position.0 as usize][parent_position.1 as usize];
        slot.parent.set(parent_slot.parent.get());
        slot = parent_slot;
    }
    slot
}

fn union_sets(grid: &Grid, a: &Slot, b: &Slot) {
    let mut root_a = find_root(grid, a);
    let mut root_b = find_root(grid, b);
    if root_a.position == root_b.position {
        return;
    }

    if root_a.rank < root_b.rank {
        std::mem::swap(&mut root_a, &mut root_b);
    }

    root_b.parent.set(root_a.position);
    if root_a.rank == root_b.rank {
        root_a.rank.set(root_a.rank.get() + 1);
    }
}

struct Positional<T> {
    left: T,
    right: T,
    up: T,
    down: T,
}

impl<T> Positional<T> {
    fn map_relative<F, U>(&self, mut f: F) -> Positional<U>
    where
        F: FnMut(&T, Direction) -> U,
    {
        Positional {
            left: f(&self.left, Direction::Right),
            up: f(&self.up, Direction::Down),
            right: f(&self.right, Direction::Left),
            down: f(&self.down, Direction::Up),
        }
    }

    fn select_connections(&self, item: Item) -> Option<(&T, &T)> {
        Some(match item {
            Item::Vertical => (&self.up, &self.down),
            Item::Horizontal => (&self.left, &self.right),
            Item::DownRight => (&self.down, &self.right),
            Item::DownLeft => (&self.down, &self.left),
            Item::UpRight => (&self.up, &self.right),
            Item::UpLeft => (&self.up, &self.left),
            Item::Obstruction | Item::Damaged => return None,
        })
    }
}

type Grid = [Vec<Slot>];

#[derive(Clone)]
struct Slot {
    item: Item,
    position: (u32, u32),
    parent: Cell<(u32, u32)>,
    rank: Cell<u32>,
}

impl Slot {
    const fn new(item: Item) -> Self {
        Self {
            item: item,
            position: (u32::MAX, u32::MAX),
            parent: Cell::new((u32::MAX, u32::MAX)),
            rank: Cell::new(0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Item {
    const fn has_connection(self, direction: Direction) -> Option<bool> {
        Some(match self {
            Self::Obstruction => false,
            Self::Damaged => return None,
            Self::Vertical => matches!(direction, Direction::Up | Direction::Down),
            Self::Horizontal => matches!(direction, Direction::Left | Direction::Right),
            Self::DownRight => matches!(direction, Direction::Down | Direction::Right),
            Self::DownLeft => matches!(direction, Direction::Down | Direction::Left),
            Self::UpRight => matches!(direction, Direction::Up | Direction::Right),
            Self::UpLeft => matches!(direction, Direction::Up | Direction::Left),
        })
    }

    const fn is_trace(self) -> bool {
        !matches!(self, Self::Obstruction | Self::Damaged)
    }

    const fn base_print_time(self) -> usize {
        match self {
            Item::Obstruction => 0,
            Item::Damaged => 0,
            Item::Vertical => 2,
            Item::Horizontal => 3,
            Item::DownRight => 5,
            Item::DownLeft => 7,
            Item::UpRight => 11,
            Item::UpLeft => 13,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}
