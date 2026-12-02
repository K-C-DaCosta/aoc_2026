pub const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn calculate_max_robot_distance(program: &str) -> usize {
    let mut suboptimal_program = program.to_string();
    let mut optimal_program = String::new();
    let mut possible_decisions: Vec<(char, usize)> = vec![];
    let mut current_distance = 0usize;
    while !suboptimal_program.is_empty() {
        possible_decisions.clear();
        for possible_instruction in WAYPOINTS.iter().copied() {
            optimal_program.push(possible_instruction);
            let score = calculate_robot_distance_with_start(
                current_distance,
                &optimal_program[optimal_program.len() - 1..],
            );
            optimal_program.pop();
            possible_decisions.push((possible_instruction, current_distance + score));
        }
        possible_decisions.sort_by_key(|(_, score)| *score);
        possible_decisions.reverse();

        for (key, best_distance) in possible_decisions.iter().copied() {
            if let Some(key_position) = suboptimal_program.find(key) {
                suboptimal_program.remove(key_position);
                optimal_program.push(key);
                current_distance = best_distance;
                break;
            }
        }
    }
    current_distance
}

pub fn calculate_robot_distance(program: &str) -> usize {
    calculate_robot_distance_with_start(0, program)
}

pub fn calculate_robot_distance_with_start(start_position: usize, program: &str) -> usize {
    let get_waypoint = |k| WAYPOINTS[(start_position + k) % WAYPOINTS.len()];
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
pub fn parts_1_and_2() {
    let program = "obbvb";
    assert_eq!(calculate_robot_distance(program), 16);
    let program = "roygbv";
    assert_eq!(calculate_robot_distance(program), 11);
    let program = "vbgyor";
    assert_eq!(calculate_robot_distance(program), 30);
    let program = "vvvvvv";
    assert_eq!(calculate_robot_distance(program), 35);

    let real_program = std::fs::read_to_string("./puzzle_inputs/day_2/input1.txt")
        .expect("Failed to read file")
        .trim()
        .to_string();
    println!(
        "Question 3] part 1 = \"{}\" ",
        calculate_robot_distance(&real_program)
    );

    assert_eq!(calculate_max_robot_distance("vrvbvg"), 33);
    assert_eq!(calculate_max_robot_distance("groovyyoyo"), 55);

    println!(
        "Question 3] part 2 = \"{}\"",
        calculate_max_robot_distance(&real_program)
    );
}
pub fn main() {
    parts_1_and_2();
}
