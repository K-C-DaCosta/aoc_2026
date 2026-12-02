use aoc_2026::day_2::*; 
pub fn question_3() {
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
pub fn main(){
    question_3();
}
