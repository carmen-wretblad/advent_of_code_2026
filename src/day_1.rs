use std::{cmp::Reverse, collections::HashMap, collections::hash_map::*, fs::read_to_string};

fn read_input() -> Vec<usize> {
    read_to_string("input/1.txt")
        .unwrap()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect()
}

pub fn day_1() {
    let input = read_input();
    let mut map: HashMap<usize, usize> = HashMap::new();
    for number in input {
        if let Entry::Vacant(e) = map.entry(number) {
            e.insert(1);
        } else {
            *map.get_mut(&number).unwrap() += 1;
        }
    }
    let mut counted_numbers: Vec<(usize, usize)> = map.into_iter().collect();
    println!("innitial numbers: {:?}", counted_numbers);
    counted_numbers.sort_by_key(|x| Reverse(x.1));
    println!("sorted numbers: {:?}", counted_numbers);
}
