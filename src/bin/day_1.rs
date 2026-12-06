use std::collections::HashMap;
use std::fs;

fn read_file(fp: &str) -> String {
    let items = fs::read_to_string(fp).unwrap();
    println!("Found {} items", items.split_whitespace().count());
    items
}

fn solve_part_one(items: &str) -> u32 {
    let mut item_map: HashMap<&str, u32> = HashMap::new();
    for i in items.split_whitespace() {
        let count = item_map.entry(i).or_insert(0);
        *count += 1;
    }

    let mut counted_items: Vec<_> = item_map.iter().collect();
    counted_items.sort_by(|a, b| b.1.cmp(a.1));

    let mut result: u32 = 1;
    for i in 0..3 {
        let key: u32 = counted_items[i].0.trim().parse().unwrap();
        result *= key;
    }

    result
}

fn solve_part_two(items: &str) -> u32 {
    let mut item_map: HashMap<&str, u32> = HashMap::new();
    for i in items.split_whitespace() {
        let count = item_map.entry(i).or_insert(0);
        *count += 1;
    }

    let mut counted_items: Vec<_> = item_map.iter().collect();
    counted_items.sort_by(|a, b| a.1.cmp(b.1));

    let mut result: u32 = 1;
    for i in 0..3 {
        let key: u32 = counted_items[i].0.trim().parse().unwrap();
        result *= key;
    }

    result
}

fn main() {
    let file_path = "input/day_1.txt";
    let items = read_file(file_path);
    println!("Part one result: {}", solve_part_one(&items));
    println!("Part two result: {}", solve_part_two(&items));
}
