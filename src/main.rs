use std::env;
mod day_1;
mod day_2;
use crate::day_1::*;
use crate::day_2::*;
use std::fs::read_to_string;
fn main() {
    let args: Vec<String> = env::args().collect();
    let val: i32 = args[1].parse().unwrap();
    let input =
        read_to_string(("input/".to_string() + &val.to_string() + ".txt").as_str()).unwrap();
    println!("{:?}", val);
    match val {
        1 => day_1(input),
        2 => day_2(input),
        _ => todo!(),
    }
}
