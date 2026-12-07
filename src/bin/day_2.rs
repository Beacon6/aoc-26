use std::fs;

fn read_file(fp: &str) -> String {
    let items = fs::read_to_string(fp).unwrap();
    println!("Found {} items", items.len());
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

fn main() {
    let file_path = "input/day_2.txt";
    let items = read_file(file_path);
    println!("Part one result: {}", solve_part_one(&items));
}
