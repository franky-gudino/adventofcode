use std::collections::HashSet;

pub fn solve(contents: String) {
    let forest = parse_contents(contents);

    let squares = find_all_squares(&forest);
    let rotated_squares = find_all_rotated_squares(&forest);

    println!("Day 3:\n-----------------");
    println!("[Part 1] Total squares: {squares}");
    println!("[Part 1] Total squares: {rotated_squares}");
}

fn find_all_rotated_squares(forest: &Vec<Vec<bool>>) -> u64 {
    let mut trees: Vec<(isize, isize)> = Vec::new();
    let mut tree_hash: HashSet<(isize, isize)> = HashSet::new();
    let mut count = 0;

    // 1. populate trees and tree_hash
    for i in 0..forest.len() {
        for j in 0..forest[0].len() {
            if forest[i][j] {
                trees.push((i as isize, j as isize));
                tree_hash.insert((i as isize, j as isize));
            }
        }
    }

    // 2.loop through all trees, find a "top" left corner first and then all possible "top" rights
    for top_left in &trees {
        for top_right in &trees {
            if *top_left == *top_right {
                continue;
            }

            // 3. derive the 90 degree rotation vector
            let (dr, dc) = sub_tuple(*top_right, *top_left);
            let (wr, wc) = (dc, -dr);

            let bottom_corner_1 = add_tuple(*top_right, (wr, wc));
            let bottom_corner_2 = add_tuple(*top_left, (wr, wc));

            // 4. check if computed bottom corners are trees
            if tree_hash.contains(&bottom_corner_1) && tree_hash.contains(&bottom_corner_2) {
                count += 1;
            }
        }
    }

    count / 4
}

fn sub_tuple(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 - b.0, a.1 - b.1)
}

fn add_tuple(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 + b.0, a.1 + b.1)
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
