use std::collections::HashMap;

const SAMPLE_1: &str = r"#...#
.....
.....
.....
#...#";

const SAMPLE_2: &str = r".#..#
.....
.....
.#..#
.....";

const SAMPLE_3: &str = r".....
.....
.##..
.##..
.....";

const SAMPLE_4: &str = r"#.###
.##.#
##.##
.#.#.
.##.#";
const SAMPLE_5: &str = r"#..#
.##.
.##.
#..#";

const SAMPLE_10: &str = r"#####
#####
#####
#####
#####";

const ROTATED_SAMPLE_2: &str = r".#...
....#
.....
#....
...#.";
const ROTATED_SAMPLE_6: &str = r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
const ROTATED_SAMPLE_7: &str = r"#.###
.##.#
##.##
.#.#.
.##.#";
const ROTATED_SAMPLE_8: &str = r"#######
#######
#######
#######
#######
#######
#######";
fn count_squares(map: &str) -> usize {
    let mut count = 0;
    let cols = map
        .lines()
        .next()
        .map(|line| line.len())
        .expect("Failed to get column length");
    let rows = map
        .lines()
        .enumerate()
        .last()
        .map(|(row_idx, _)| row_idx)
        .expect("Failed to last row idx")
        + 1;
    println!("rows = {rows}, cols = {cols}");
    //println!("------");

    let grid = map.chars().collect::<Vec<_>>();

    let get_idx = |i, j| i * (cols + 1) + j;
    let get = |i, j| grid[get_idx(i, j)];

    /*for row in 0..rows {
        for col in 0..cols {
            print!("{}", get(row, col));
        }
        print!("\n");
    }*/
    for i in 0..rows {
        for j in 0..cols {
            for side_length in 1..rows.max(cols) {
                let corners = [
                    (i, j),
                    (i + side_length, j),
                    (i, j + side_length),
                    (i + side_length, j + side_length),
                ];
                let all_bounded = || corners.iter().copied().all(|(i, j)| i < rows && j < cols);
                let all_trees = || corners.iter().copied().all(|(i, j)| get(i, j) == '#');
                if !all_bounded() {
                    break;
                }
                if all_trees() {
                    count += 1;
                }
            }
        }
    }
    count
}

fn count_squares_with_rotations(map: &str) -> usize {
    let mut count = 0;
    let cols = (map
        .lines()
        .next()
        .map(|line| line.len())
        .expect("Failed to get column length")) as isize;
    let rows = (map
        .lines()
        .enumerate()
        .last()
        .map(|(row_idx, _)| row_idx)
        .expect("Failed to last row idx")
        + 1) as isize;
    println!("rows = {rows}, cols = {cols}");
    //println!("------");

    let grid = map.chars().collect::<Vec<_>>();
    let get_idx = |i, j| i * (cols + 1) + j;
    let get = |i: isize, j: isize| grid[get_idx(i, j) as usize];
    let mut tree_list = (0..rows)
        .flat_map(|i| (0..cols).map(move |j| (i, j)))
        .filter(|&(i, j)| get(i, j) == '#')
        .collect::<Vec<_>>();

    // sort points by column
    tree_list.sort_by_key(|(_i, j)| *j);

    let mut square_cache = std::collections::HashSet::<[isize; 4]>::new();
    let mut square_key = [-1isize; 4];

    for (mut point_idx, (i_0, j_0)) in tree_list.iter().copied().enumerate() {
        while point_idx < tree_list.len() && tree_list[point_idx].1 == j_0 {
            point_idx += 1;
        }

        let possible_square_candidates = &tree_list[point_idx..];
        for (i_1, j_1) in possible_square_candidates.iter().copied() {
            let disp_x = j_1 - j_0;
            let disp_y = i_1 - i_0;
            let perp_x = disp_y;
            let perp_y = -disp_x;
            let completed_square = [
                (i_0, j_0),
                (i_0 - perp_y, j_0 - perp_x),
                (i_1, j_1),
                (i_1 - perp_y, j_1 - perp_x),
            ];
            let all_bounded = || {
                completed_square
                    .iter()
                    .copied()
                    .all(|(i, j)| i >= 0 && j >= 0 && i < rows && j < cols)
            };
            let all_trees = || {
                completed_square
                    .iter()
                    .copied()
                    .all(|(i, j)| get(i, j) == '#')
            };
            let update_square_key = |square_key: &mut [isize; 4]| {
                completed_square
                    .iter()
                    .copied()
                    .zip(square_key.iter_mut())
                    .for_each(|((i, j), out)| *out = get_idx(i, j));
                square_key.sort();
            };
            update_square_key(&mut square_key);
            if all_bounded() && !square_cache.contains(&square_key) && all_trees() {
                count += 1;
                square_cache.insert(square_key);
            }
        }
    }
    count
}

pub fn main() {
    /*assert_eq!(count_squares(SAMPLE_1), 1);
    assert_eq!(count_squares(SAMPLE_2), 1);
    assert_eq!(count_squares(SAMPLE_3), 1);
    assert_eq!(count_squares(SAMPLE_4), 1);
    assert_eq!(count_squares(SAMPLE_5), 2);
    assert_eq!(count_squares(SAMPLE_10), 30);*/
    assert_eq!(
        count_squares_with_rotations(ROTATED_SAMPLE_2),
        1,
        "ROTATED_SAMPLE_2 FAILED"
    );
    assert_eq!(
        count_squares_with_rotations(ROTATED_SAMPLE_6),
        6,
        "ROTATED_SAMPLE_6 FAILED"
    );

    assert_eq!(
        count_squares_with_rotations(ROTATED_SAMPLE_7),
        5,
        "ROTATED_SAMPLE_7 FAILED"
    );

    assert_eq!(
        count_squares_with_rotations(ROTATED_SAMPLE_8),
        196,
        "ROTATED_SAMPLE_8 FAILED"
    );

    let real_tree_map = std::fs::read_to_string("./puzzle_inputs/day_3/input.txt")
        .expect("Failed to read into string");
    let num_squares = count_squares(&real_tree_map);
    println!("Question 1]  num squares in map = \"{num_squares}\"");
    let num_squares = count_squares_with_rotations(&real_tree_map);
    println!("Question 2]  num squares in map = \"{num_squares}\"");
}
