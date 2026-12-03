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

pub fn main() {
    assert_eq!(count_squares(SAMPLE_1), 1);
    assert_eq!(count_squares(SAMPLE_2), 1);
    assert_eq!(count_squares(SAMPLE_3), 1);
    assert_eq!(count_squares(SAMPLE_4), 1);
    assert_eq!(count_squares(SAMPLE_5), 2);
    assert_eq!(count_squares(SAMPLE_10), 30);
    let real_tree_map = std::fs::read_to_string("./puzzle_inputs/day_3/input.txt")
        .expect("Failed to read into string");
   let num_squares = count_squares(&real_tree_map); 
   println!("Question 1]  num squares in map = \"{num_squares}\"");
    
}
