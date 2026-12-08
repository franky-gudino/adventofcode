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
            if forest[i][j] {
                count += squares_made_with_top_left(i, j, forest);
            }
        }
    }

    count
}

fn squares_made_with_top_left(i: usize, j: usize, forest: &Vec<Vec<bool>>) -> u64 {
    let mut squares = 0;

    for top_right in (j + 1)..forest[i].len() {
        if forest[i][top_right] {
            let square_side_len = top_right - j;

            if i + square_side_len < forest.len()
                && forest[i + square_side_len][j]
                && forest[i + square_side_len][top_right]
            {
                squares += 1;
            }
        }
    }

    squares
}

fn parse_contents(contents: String) -> Vec<Vec<bool>> {
    contents
        .lines()
        .map(|row| row.chars().map(|char| char == '#').collect())
        .collect()
}
