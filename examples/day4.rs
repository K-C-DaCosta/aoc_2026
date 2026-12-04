use rayon::prelude::*;
use std::collections::{HashMap, VecDeque};

const BARCODE_COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

#[derive(Hash, PartialEq, Clone, Eq)]
pub struct ProgramState {
    program: Vec<char>,
}
impl ProgramState {
    fn can_generate_barcode(&self, barcode: &[char]) -> bool {
        let program = &self.program;
        !program.is_empty()
            && barcode.iter().enumerate().all(|(bar_position, bar_color)| {
                program[bar_position % program.len()] == *bar_color || *bar_color == '?'
            })
    }
}

#[derive(Copy, Clone, PartialEq, Hash)]
pub struct StateId(usize);

pub fn minimum_instruction_count(barcode: &str) -> usize {
    let barcode = barcode.chars().collect::<Vec<_>>();
    let mut state_pool = vec![];
    let allocate_state = |state_pool: &mut Vec<ProgramState>, state: ProgramState| {
        state_pool.push(state);
        StateId(state_pool.len() - 1)
    };
    let mut queue = VecDeque::new();
    let mut visisted = HashMap::<ProgramState, StateId>::new();
    let root_state_id = allocate_state(&mut state_pool, ProgramState { program: vec![] });
    queue.push_back(root_state_id);
    while let Some(id) = queue.pop_front() {
        let mut program_state = state_pool[id.0].clone();
        if program_state.can_generate_barcode(&barcode) {
            /*println!("Found solution");
            println!(
                "smallest program is = {}",
                program_state.program.iter().collect::<String>()
            );*/
            return program_state.program.len();
        }
        for choice in BARCODE_COLORS {
            program_state.program.push(choice);
            if !visisted.contains_key(&program_state) {
                queue.push_back(allocate_state(&mut state_pool, program_state.clone()));
                visisted.insert(program_state.clone(), id);
            }
            program_state.program.pop();
        }
    }
    0
}

pub fn main() {
    let example_1 = "rgbrgbrgbr";
    assert_eq!(minimum_instruction_count(example_1), 3);
    let example_2 = "?rv";
    assert_eq!(minimum_instruction_count(example_2), 2);
    let example_3 = "o??v???y";
    assert_eq!(minimum_instruction_count(example_3), 5);
    let everything = [
        "rgbrgbrgbr",
        "?rv",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
    ];
    assert_eq!(
        everything
            .iter()
            .map(|barcode| minimum_instruction_count(barcode))
            .sum::<usize>(),
        16
    );

    let input = std::fs::read_to_string("./puzzle_inputs/day_4/input.txt")
        .expect("Failed to read puzzle input");

    let programs = input.lines().collect::<Vec<_>>();

    let total = programs
        .par_iter()
        .copied()
        .map(minimum_instruction_count)
        .sum::<usize>();
    println!("Problem 1]  total = \"{total}\"");
}
