use std::env;
mod day_1;
use crate::day_1::*;
fn main() {
    let args: Vec<String> = env::args().collect();
    let val = args[1].parse().unwrap();
    println!("{:?}", val);
    match val {
        1 => day_1(),
        _ => todo!(),
    }
}
