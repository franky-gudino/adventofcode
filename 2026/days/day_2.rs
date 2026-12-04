use std::{
    cmp::Reverse,
    collections::{HashMap, hash_map::Entry},
};

pub fn solve(contents: String) {
    let distance_map = create_distance_map();

    let part_1_distance = get_part_1_distance(&contents, &distance_map);
    let part_2_distance = get_part_2_distance(&contents, &distance_map);

    println!("Day 2:\n-----------------");
    println!("[Part 1] Total distance: {part_1_distance}");
    println!("[Part 2] Total distance: {part_2_distance}");
}

fn get_part_2_distance(contents: &String, distance_map: &HashMap<char, HashMap<char, u64>>) -> u64 {
    // 1. create a map of available colors that can be used from instructions
    let mut available_colors: HashMap<char, u64> = HashMap::new();

    for color in contents.trim().chars() {
        *available_colors.entry(color).or_insert(0) += 1;
    }

    // 2. loop over map, decrement and remove entry if count is <= 0
    let mut curr_color = 'r';
    let mut total_dist = 0;

    while !available_colors.is_empty() {
        // 2a. create a vec of tuples sorted by value of the distances of each color in relation to the current color
        let mut next_colors_sorted_by_distance: Vec<(&char, &u64)> =
            distance_map.get(&curr_color).unwrap().iter().collect();

        next_colors_sorted_by_distance.sort_by_key(|&(_, dist)| Reverse(dist));

        // 2b. loop through each entry of possible next colors
        // if available colors contains, add that distance to total and set new color
        // decrement the count from available colors or remove if <= 0
        for (color, distance) in next_colors_sorted_by_distance {
            if available_colors.contains_key(color) {
                total_dist += distance;
                curr_color = *color;

                if let Entry::Occupied(mut entry) = available_colors.entry(*color) {
                    *entry.get_mut() -= 1;
                    if *entry.get() == 0 {
                        entry.remove();
                    }
                }

                break;
            }
        }
    }

    total_dist
}

fn get_part_1_distance(contents: &String, distance_map: &HashMap<char, HashMap<char, u64>>) -> u64 {
    let mut curr_color = 'r';
    let mut total_dist = 0;

    // O(n) runtime, using hard-coded hashmap to determine distance between current color and instruction color
    for color in contents.trim().chars() {
        let current_available_distances = distance_map.get(&curr_color).unwrap();
        let distance_from_curr_color = current_available_distances.get(&color).unwrap();

        total_dist += distance_from_curr_color;
        curr_color = color;
    }

    total_dist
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
