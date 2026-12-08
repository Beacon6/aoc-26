use std::collections::HashMap;
use std::fs;
use std::iter;

fn read_file(fp: &str) -> String {
    let items = fs::read_to_string(fp).unwrap();
    println!("Found {} items", items.trim().len());
    items
}

fn solve_part_one(items: &str) -> u32 {
    let mut waypoints = "roygbv".chars().cycle();
    waypoints.next();

    let mut steps: u32 = 0;
    for i in items.trim().chars() {
        loop {
            let current_waypoint = waypoints.next().unwrap();
            steps += 1;

            if i == current_waypoint {
                break;
            }
        }
    }

    steps
}

fn count_waypoints(items: &str) -> HashMap<char, usize> {
    let mut items_map: HashMap<char, usize> = HashMap::new();
    for i in items.trim().chars() {
        let count = items_map.entry(i).or_insert(0);
        *count += 1;
    }
    items_map
}

fn solve_part_two(items: &str) -> u32 {
    let items_map = count_waypoints(&items);
    let order = "rvbgyo".chars();
    let mut reordered_items = String::new();

    for o in order {
        let count = match items_map.get(&o) {
            Some(c) => c,
            None => continue,
        };
        reordered_items.extend(iter::repeat_n(o, *count));
    }

    solve_part_one(&reordered_items)
}

fn main() {
    let file_path = "input/day_2.txt";
    let items = read_file(file_path);
    println!("Part one result: {}", solve_part_one(&items));
    println!("Part two result: {}", solve_part_two(&items));
}
