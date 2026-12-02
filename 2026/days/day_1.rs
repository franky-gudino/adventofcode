use std::collections::HashMap;

enum Direction {
    Forward,
    Reverse,
}

pub fn solve(contents: String) {
    let container_ids = parse_contents(contents);

    // 1. create a HashMap (to preserve deterministic ordering instead of HashMap) of each id's frequencies
    let container_freq = count_common_ids(&container_ids);

    // 2. bucket sort to get the top/bottom 3 frequent ids. O(n)
    let product_of_top_3 = bucket_sort(&container_freq, container_ids.len(), Direction::Reverse);
    let product_of_bottom_3 = bucket_sort(&container_freq, container_ids.len(), Direction::Forward);

    println!("Day 1:\n-----------------");
    println!("[Part 1] 3 most common ids multiplied: {product_of_top_3}");
    println!("[Part 2] 3 least common ids multiplied: {product_of_bottom_3}");
}

fn bucket_sort(container_freq: &HashMap<u64, usize>, n: usize, dir: Direction) -> u64 {
    let mut buckets: Vec<Vec<u64>> = vec![Vec::new(); n + 1];
    let mut top_three_ids = Vec::with_capacity(3);

    //buckets where frequency is the index
    for (id, freq) in container_freq {
        buckets[*freq].push(*id);
    }

    // reverse for top 3, forward for bottom 3
    for bucket in match dir {
        Direction::Reverse => buckets.into_iter().rev().collect(),
        Direction::Forward => buckets,
    } {
        for id in bucket {
            top_three_ids.push(id);

            if top_three_ids.len() == 3 {
                break;
            }
        }
    }

    top_three_ids[0] * top_three_ids[1] * top_three_ids[2]
}

fn count_common_ids(container_ids: &Vec<u64>) -> HashMap<u64, usize> {
    let mut container_freq: HashMap<u64, usize> = HashMap::new();

    for id in container_ids {
        let freq = container_freq.entry(*id).or_insert(0);
        *freq += 1;
    }

    container_freq
}

fn parse_contents(contents: String) -> Vec<u64> {
    contents
        .lines()
        .map(|id| id.parse::<u64>().unwrap())
        .collect()
}
