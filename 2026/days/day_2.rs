use std::collections::HashMap;

pub fn solve(contents: String) {
    let distance_map = create_distance_map();
    let mut curr_color = 'r';
    let mut total_dist = 0;

    // O(n) runtime, using hard-coded hashmap to determine distance between current color and instruction color
    for color in contents.trim().chars() {
        let current_available_distances = distance_map.get(&curr_color).unwrap();
        let distance_from_curr_color = current_available_distances.get(&color).unwrap();

        total_dist += distance_from_curr_color;
        curr_color = color;
    }

    println!("Day 2:\n-----------------");
    println!("[Part 1] Total distance: {total_dist}");
}

fn create_distance_map() -> HashMap<char, HashMap<char, u64>> {
    HashMap::from([
        (
            'r',
            HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]),
        ),
        (
            'o',
            HashMap::from([('r', 5), ('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4)]),
        ),
        (
            'y',
            HashMap::from([('r', 4), ('o', 5), ('y', 6), ('g', 1), ('b', 2), ('v', 3)]),
        ),
        (
            'g',
            HashMap::from([('r', 3), ('o', 4), ('y', 5), ('g', 6), ('b', 1), ('v', 2)]),
        ),
        (
            'b',
            HashMap::from([('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6), ('v', 1)]),
        ),
        (
            'v',
            HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]),
        ),
    ])
}
