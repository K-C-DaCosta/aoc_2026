use std::collections::HashMap;
pub mod day_1 {
    use super::*;
    pub fn sorted_frequency_list_ascending(input_list: &[i32]) -> Vec<(i32, i32)> {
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
}
pub mod day_2 {
    use super::*;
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
}
