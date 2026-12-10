use std::cmp::Reverse;
use std::collections::BinaryHeap;

use ahash::{HashMap, HashSet};
use anyhow::Result;

const INPUT: &str = include_str!("input.txt");

pub fn run() -> Result<()> {
    let mut zones = Vec::new();
    let mut current_zone = Zone::default();
    for line in INPUT.lines() {
        if line.is_empty() {
            zones.push(std::mem::take(&mut current_zone));
        }

        let y = current_zone.grid.len() as i32;

        let mut row = Vec::new();
        for char in line.chars() {
            let x = row.len() as i32;

            let mut is_path = true;
            match char {
                '.' => {}
                '#' => is_path = false,
                '@' => current_zone.robot_positions.push((x, y)),
                'S' => current_zone.shelter_positions.push((x, y)),
                _ => unreachable!(),
            };

            row.push(i32::MAX - is_path as i32);
        }
        current_zone.grid.push(row);
    }
    assert!(!current_zone.grid.is_empty());
    zones.push(current_zone);

    let mut result_part1 = 1;
    let mut result_part2 = 1;
    for mut zone in zones {
        assert_eq!(zone.robot_positions.len(), zone.shelter_positions.len());
        zone.compute_distances();
        result_part1 *= zone.find_total_shortest_path();
        result_part2 *= zone.find_broadcasted_shortest_path();
    }

    println!("part1: {result_part1}");
    println!("part2: {result_part2}");
    Ok(())
}

#[derive(Default)]
struct Zone {
    robot_positions: Vec<(i32, i32)>,
    shelter_positions: Vec<(i32, i32)>,
    grid: Vec<Vec<i32>>,
}

impl Zone {
    fn get(&self, (x, y): (i32, i32)) -> i32 {
        self.grid[y as usize][x as usize]
    }

    fn compute_distances(&mut self) {
        for &shelter in &self.shelter_positions {
            let mut stack = vec![(shelter, 0)];
            while let Some((current, distance)) = stack.pop() {
                self.grid[current.1 as usize][current.0 as usize] = distance;

                for (dx, dy) in DIRS {
                    let neighbour = (current.0 + dx, current.1 + dy);
                    if self.get(neighbour) != i32::MAX - 1 {
                        continue;
                    }

                    stack.push((neighbour, distance + 1));
                }
            }
        }
    }

    fn find_total_shortest_path(&self) -> usize {
        let mut result = 0;
        for &from in &self.robot_positions {
            result += self.get(from) as usize;
        }
        result
    }

    fn find_broadcasted_shortest_path(&self) -> usize {
        #[derive(PartialEq, Eq, PartialOrd, Ord)]
        struct PriorityNode {
            guess_cost: Reverse<i32>,
            items: Vec<(i32, i32)>,
        }

        struct Node {
            came_from: Option<Vec<(i32, i32)>>,
            known_cost: i32,
            guess_cost: i32,
        }

        let mut in_open_set = HashSet::default();
        let mut open_set = BinaryHeap::<PriorityNode>::new();
        let mut nodes = HashMap::<Vec<(i32, i32)>, Node>::default();

        let h = |n: &[(i32, i32)]| n.iter().map(|&n| self.get(n)).max().unwrap();

        in_open_set.insert(self.robot_positions.clone());
        open_set.push(PriorityNode {
            guess_cost: Reverse(h(&self.robot_positions)),
            items: self.robot_positions.clone(),
        });
        nodes.insert(
            self.robot_positions.clone(),
            Node {
                came_from: None,
                known_cost: 0,
                guess_cost: i32::MAX,
            },
        );

        let mut neighbours = Vec::new();
        while let Some(current) = open_set.pop() {
            in_open_set.remove(&current.items);
            if std::iter::zip(&current.items, &self.shelter_positions).all(|(a, b)| a == b) {
                break;
            }

            for (dx, dy) in DIRS {
                let batch = current
                    .items
                    .iter()
                    .map(|item| {
                        let next = (item.0 + dx, item.1 + dy);
                        if self.get(next) == i32::MAX {
                            *item
                        } else {
                            next
                        }
                    })
                    .collect::<Vec<_>>();
                neighbours.push(batch);
            }

            let next_cost = nodes[&current.items].known_cost + 1;
            for neighbour in neighbours.drain(..) {
                let neighbour_node = nodes.entry(neighbour.clone()).or_insert_with(|| Node {
                    came_from: None,
                    known_cost: i32::MAX,
                    guess_cost: i32::MAX,
                });
                if next_cost < neighbour_node.known_cost {
                    neighbour_node.came_from = Some(current.items.clone());
                    neighbour_node.known_cost = next_cost;
                    neighbour_node.guess_cost = next_cost + h(&neighbour);
                    if !in_open_set.insert(neighbour.clone()) {
                        open_set.retain(|priority| priority.items != neighbour);
                    }

                    open_set.push(PriorityNode {
                        guess_cost: Reverse(neighbour_node.guess_cost),
                        items: neighbour,
                    });
                }
            }
        }

        nodes[&self.shelter_positions].known_cost as usize
    }
}

const DIRS: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
