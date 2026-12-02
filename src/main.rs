use aoc_2026::sorted_frequency_list_ascending;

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

fn question_3() {
    let program = "obbvb";
    assert_eq!(calculate_robot_distance(program), 16);
    let program = "roygbv";
    assert_eq!(calculate_robot_distance(program), 11);
    let program = "vbgyor";
    assert_eq!(calculate_robot_distance(program), 30);
    let program = "vvvvvv";
    assert_eq!(calculate_robot_distance(program), 35);

    let real_program = std::fs::read_to_string("./puzzle_inputs/day2/input1.txt")
        .expect("Failed to read file")
        .trim()
        .to_string();
    println!(
        "Question 3] part 1 = \"{}\" ",
        calculate_robot_distance(&real_program)
    );

    assert_eq!(calculate_max_robot_distance("vrvbvg"), 33);
    assert_eq!(calculate_max_robot_distance("groovyyoyo"), 55);

    println!("Question 3] part 2 = \"{}\"",calculate_max_robot_distance(&real_program));
}
pub fn calculate_max_robot_distance(program: &str) -> usize {
    let mut suboptimal_program = program.to_string();
    let mut optimal_program = String::new();
    let waypoints = "roygbv".chars().collect::<Vec<_>>();
    let mut possible_decisions: Vec<(char, usize)> = vec![];

    while !suboptimal_program.is_empty() {
        possible_decisions.clear();
        for possible_instruction in waypoints.iter().copied() {
            optimal_program.push(possible_instruction);
            let score = calculate_robot_distance(&optimal_program);
            optimal_program.pop();
            possible_decisions.push((possible_instruction, score));
        }
        possible_decisions.sort_by_key(|(_, score)| *score);
        possible_decisions.reverse();
        for (key, _dist) in possible_decisions.iter().copied() {
            if let Some(position) = suboptimal_program.find(key) {
                suboptimal_program.remove(position);
                optimal_program.push(key);
                break;
            }
        }
    }
    calculate_robot_distance(&optimal_program)
}

pub fn calculate_robot_distance(program: &str) -> usize {
    let waypoints = "roygbv".chars().collect::<Vec<_>>();
    let get_waypoint = |k| waypoints[k % waypoints.len()];
    let mut robot_position = 0;
    for target in program.chars() {
        if get_waypoint(robot_position) == target {
            robot_position += 1;
        }
        while get_waypoint(robot_position) != target {
            robot_position += 1;
        }
    }
    robot_position
}

fn main() {
    question_1();
    question_2();
    question_3();
}
