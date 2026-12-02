use aoc_2026::day_1::*;
pub fn question_1() {
    let input_list = std::fs::read_to_string("./puzzle_inputs/day_1/input.txt")
        .expect("Failed to parse file")
        .lines()
        .flat_map(|line| line.parse::<i32>().ok())
        .collect::<Vec<_>>();
    let mut id_freq_list = sorted_frequency_list_ascending(&input_list);
    id_freq_list.reverse();
    let product = id_freq_list[0..3]
        .iter()
        .map(|(id, _freq)| id)
        .copied()
        .product::<i32>();
    println!("[Question 1 ] most frequent product = {product}");
}
pub fn question_2() {
    let input_list = std::fs::read_to_string("./puzzle_inputs/day_1/input.txt")
        .expect("Failed to parse file")
        .lines()
        .flat_map(|line| line.parse::<i32>().ok())
        .collect::<Vec<_>>();
    let id_freq_list = sorted_frequency_list_ascending(&input_list);
    let product = id_freq_list[0..3]
        .iter()
        .copied()
        .map(|(id, _)| id)
        .product::<i32>();
    println!("[Question 2 ] most infrequent product = {product}");
}

fn main() {
    question_1();
    question_2();
}
