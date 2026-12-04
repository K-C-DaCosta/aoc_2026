use rayon::prelude::*;
use std::collections::{HashMap, VecDeque};

const BARCODE_COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn valid_program(program: &[char], barcode: &[char]) -> bool {
    !program.is_empty()
        && barcode
            .iter()
            .enumerate()
            .all(|(barcode_col_idx, barcode_col)| {
                program[barcode_col_idx % program.len()] == *barcode_col || *barcode_col == '?'
            })
}

pub fn min_program_len(barcode: &str) -> usize {
    let barcode = barcode.chars().collect::<Vec<_>>();
    let mut program_buffer = vec!['?'; barcode.len()];
    let max_program_length = barcode.len();
    for program_length in 1..max_program_length {
        let program = &mut program_buffer[0..program_length];
        program.fill('.');
        let mut valid_program = true;
        for (barcode_idx, barcode_color) in barcode.iter().copied().enumerate() {
            let col_idx = barcode_idx % program_length;
            if barcode_color != '?' && program[col_idx] == '.' {
                program[col_idx] = barcode_color;
            } else if barcode_color != '?' && program[col_idx] != barcode_color {
                valid_program = false;
                break;
            }
        }
        if valid_program {
            return program_length;
        }
    }
    max_program_length
}

pub fn main() {
    let example_1 = "rgbrgbrgbr";
    assert_eq!(min_program_len(example_1), 3);
    let example_2 = "?rv";
    assert_eq!(min_program_len(example_2), 2);
    let example_3 = "o??v???y";
    assert_eq!(min_program_len(example_3), 5);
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
            .map(|barcode| min_program_len(barcode))
            .sum::<usize>(),
        16
    );

    let big_string = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
    assert_eq!(min_program_len(big_string), 16);

    let input = std::fs::read_to_string("./puzzle_inputs/day_4/input.txt")
        .expect("Failed to read puzzle input");

    let programs = input.lines().collect::<Vec<_>>();

    let total = programs
        .par_iter()
        .copied()
        .map(min_program_len)
        .sum::<usize>();
    println!("Problem 1]  total = \"{total}\"");

    println!(
        "Problem 2] min_size = {}",
        &min_program_len(&programs.iter().copied().collect::<String>())
    );
}
