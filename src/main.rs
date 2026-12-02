use std::collections::HashMap;

fn question_1() {
    let input_list = std::fs::read_to_string("./puzzle_inputs/problem1/input.txt")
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
fn question_2() {
    let input_list = std::fs::read_to_string("./puzzle_inputs/problem1/input.txt")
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
    println!("[Question 2] most infrequent product = {product}");
}
fn sorted_frequency_list_ascending(input_list: &[i32]) -> Vec<(i32, i32)> {
    let mut frequency_list = HashMap::<i32, i32>::new();
    for &key in input_list {
        frequency_list
            .entry(key)
            .and_modify(|val| *val += 1)
            .or_insert(0);
    }
    let mut id_freq_list = frequency_list
        .iter()
        .map(|(&val, &freq)| (val, freq))
        .collect::<Vec<_>>();
    id_freq_list.sort_by_key(|(_, freq)| *freq);
    id_freq_list
}
fn main() {
    question_1();
    question_2();
}
