use std::fs::read_to_string;

fn read_input() -> Vec<usize> {
    read_to_string("input/1.txt")
        .unwrap()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect()
}

pub fn day_1() {
    let input = read_input();
}
