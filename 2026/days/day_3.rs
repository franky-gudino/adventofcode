pub fn solve(contents: String) {
    let forest = parse_contents(contents);

    let squares = find_all_squares(&forest);

    println!("Day 3:\n-----------------");
    println!("[Part 1] Total squares: {squares}");
}

fn find_all_squares(forest: &Vec<Vec<bool>>) -> u64 {
    let mut count = 0;

    for i in 0..forest.len() {
        for j in 0..forest[0].len() {
            if forest[i][j] && makes_a_square(i, j, forest) {
                count += 1;
            }
        }
    }

    count
}

fn makes_a_square(i: usize, j: usize, forest: &Vec<Vec<bool>>) -> bool {
    for i2 in i..forest.len() {
        for j2 in (j + 1)..forest[i2].len() {
            println!("todo");
        }
    }

    false
}

fn parse_contents(contents: String) -> Vec<Vec<bool>> {
    contents
        .lines()
        .map(|row| row.chars().map(|char| char == '#').collect())
        .collect()
}
