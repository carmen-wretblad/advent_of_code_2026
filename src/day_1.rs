use std::{cmp::Reverse, collections::HashMap, collections::hash_map::*, fs::read_to_string};

pub fn day_1(input: String) {
    println!("part 1:");
    solve(false, &input);
    println!("part 2:");
    solve(true, &input);
}

fn solve(is_part_two: bool, input: &String) {
    let input: Vec<usize> = input
        .clone()
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .collect();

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
