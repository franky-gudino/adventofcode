use std::collections::BTreeMap;

pub fn solve(contents: String) {
    let container_ids = parse_contents(contents);

    // 1. create a BTreeMap (to preserve deterministic ordering instead of HashMap) of each id's frequencies
    let container_freq = count_common_ids(&container_ids);

    // 2. bucket sort to get the top 3 frequent ids. O(n)
    let (first, second, third) = bucket_sort(&container_freq, container_ids.len());

    // 3. multiply the 3 for the result
    let result = first * second * third;

    println!("Day 1:\n-----------------");
    println!("[Part 1] 3 most common ids multiplied: {result}");
}

fn bucket_sort(container_freq: &BTreeMap<u64, usize>, n: usize) -> (u64, u64, u64) {
    let mut buckets: Vec<Vec<u64>> = vec![Vec::new(); n + 1];
    let mut top_three_ids = Vec::with_capacity(3);

    //buckets where frequency is the index
    for (id, freq) in container_freq {
        buckets[*freq].push(*id);
    }

    // loop backwards, collecting the values from first 3 non-empty buckets
    for bucket in buckets.iter().rev() {
        // NOTE: for the input, reversing or keeping order does not matter (1 in first array and 2 in second)
        // for reference, the buckets are sorted asc. So technically a HashMap would work with this input.
        for id in bucket {
            top_three_ids.push(*id);

            if top_three_ids.len() == 3 {
                break;
            }
        }
    }

    (top_three_ids[0], top_three_ids[1], top_three_ids[2])
}

fn count_common_ids(container_ids: &Vec<u64>) -> BTreeMap<u64, usize> {
    let mut container_freq: BTreeMap<u64, usize> = BTreeMap::new();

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
