use std::char;

pub fn day_2(input: String) {
    let mut old_pos = 0;
    let mut acc = 0;
    for char in input.chars() {
        let pos = match char {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            '\n' => break,
            _ => panic!("char is {char}"),
        };
        let diff = pos - old_pos;
        old_pos = pos;

        if diff > 0 {
            acc += diff;
        } else {
            acc += 6 + diff
        }
    }
    println!("{acc}");
}
