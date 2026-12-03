use std::{cmp::Reverse, collections::HashMap, collections::hash_map::*, fs::read_to_string};

fn read_input() -> Vec<usize> {
    read_to_string("input/1.txt")
        .unwrap()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect()
}

pub fn day_1() {
    println!("part 1:");
    solve(false);
    println!("part 2:");
    solve(true);
}

fn solve(is_part_two: bool) {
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
    if is_part_two {
        counted_numbers.sort_by_key(|x| x.1);
    } else {
        counted_numbers.sort_by_key(|x| Reverse(x.1));
    }
    let mut acc = 1;
    for i in 0..3 {
        acc *= counted_numbers[i].0
    }
    println!("{acc}");
}
