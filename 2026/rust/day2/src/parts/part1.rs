use std::collections::HashMap;

pub fn part1(input: &str) -> i32 {
    let code = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);
    let mut current = 0;
    let mut walked = 0;
    for c in input.chars() {
        if let Some(&num) = code.get(&c) {
            walked += if current < num {num - current} else {6 - current + num};
            current = num;
        }
    }
    return walked;
}
