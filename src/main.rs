use std::env;
mod day_1;
mod day_2;
use crate::day_1::*;
use crate::day_2::*;
use std::fs::read_to_string;
fn main() {
    let input = read_to_string("input/1.txt").unwrap();
    let args: Vec<String> = env::args().collect();
    let val = args[1].parse().unwrap();
    println!("{:?}", val);
    match val {
        1 => day_1(input),
        2 => day_2(input),
        _ => todo!(),
    }
}
