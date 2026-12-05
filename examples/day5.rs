use std::collections::{HashMap, VecDeque};

#[derive(Clone, PartialEq, Hash, Debug, Eq)]
pub struct State {
    screen: u32,
    ops: Vec<FancyOp>,
}
impl State {
    pub fn apply(self, op: FancyOp) -> Self {
        let mut new_state = self.clone();
        match op {
            FancyOp::Keypad(num) => {
                new_state.screen *= 10;
                new_state.screen += num;
            }
            FancyOp::Mul(arg) => {
                new_state.screen *= arg;
            }
            FancyOp::Div(arg) => {
                new_state.screen /= arg;
            }
            FancyOp::ReplaceDigits { src, dst } => {
                let mut val = new_state.screen;
                let mut base = 1;
                if val < 10 && src == val {
                    new_state.screen = dst;
                } else {
                    while val / base > 0 {
                        let digit = (val / base) % 10;
                        if digit == src {
                            val = (val - src * (base)) + (base) * dst;
                        }
                        base *= 10;
                    }
                    new_state.screen = val;
                }
            }
            FancyOp::Oct => {
                let mut value = new_state.screen;
                let mut base = 1;
                let mut octal = 0;
                while value > 0 {
                    let digit = value % 8;
                    value /= 8;
                    octal += digit * base;
                    base *= 10;
                }
                new_state.screen = octal;
            }
            FancyOp::Bksp => {
                new_state.screen /= 10;
            }
        }

        new_state.ops.push(op);
        new_state
    }
}
#[derive(Copy, Clone, PartialEq, Debug, Hash, Eq)]
pub enum FancyOp {
    Keypad(u32), //0-9  im guessing
    Mul(u32),
    Div(u32),
    ReplaceDigits { src: u32, dst: u32 },
    Oct,
    Bksp,
}
impl FancyOp {
    pub fn from_notation(ops: &str) -> Vec<Self> {
        ops.split(' ')
            .map(|token| token.strip_prefix('[').unwrap().strip_suffix(']').unwrap())
            .map(|token| {
                if token == "bksp" {
                    FancyOp::Bksp
                } else if token == "oct" {
                    FancyOp::Oct
                } else if let Some((src, dst)) = token.split_once("->") {
                    FancyOp::ReplaceDigits {
                        src: src.parse().unwrap(),
                        dst: dst.parse().unwrap(),
                    }
                } else if let Some(val) = token.strip_prefix('*') {
                    FancyOp::Mul(val.parse().unwrap())
                } else if let Some(val) = token.strip_prefix('/') {
                    FancyOp::Div(val.parse().unwrap())
                } else if let Ok(val) = token.parse::<u32>() {
                    FancyOp::Keypad(val)
                } else {
                    panic!("Invalid instruction")
                }
            })
            .collect::<Vec<_>>()
    }
}

pub fn solve_bfs<F: Fn(&State) -> bool>(ops_str: &str, is_valid_state: F) -> u32 {
    let parsed_ops = FancyOp::from_notation(ops_str);
    let start = State {
        screen: 0,
        ops: vec![],
    };
    let mut queue = VecDeque::new();
    let mut visited = HashMap::<u32, State>::new();
    queue.push_back(start);
    let mut sum = 0;
    while let Some(state) = queue.pop_front() {
        sum += state.screen;
        for op in parsed_ops.iter().copied() {
            let new_state = state.clone().apply(op);
            if !visited.contains_key(&new_state.screen) && is_valid_state(&new_state) {
                visited.insert(new_state.screen, state.clone());
                queue.push_back(new_state);
            }
        }
    }
    sum
}

pub fn main() {
    let operations = "[bksp] [0->3] [*6] [7] [oct] [*8] [1] [1->9] [/2]";
    println!(
        "Solution 1] \'{}\'",
        solve_bfs(operations, |new_state| new_state.ops.len() <= 3)
    );
    println!(
        "Solution 2] \'{}\'",
        solve_bfs(operations, |new_state| new_state.screen.to_string().len()
            <= 4)
    );
}
