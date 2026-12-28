use std::collections::HashMap;

pub fn part2(input: &str) -> i32 {
    let code_map = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)]);
    let code = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut amount = HashMap::new();
    for &c in code.iter() {
        amount.insert(c, 0);
    }
    for c in input.chars() {
        amount.entry(c).and_modify(|x| *x += 1);
    }

    let mut current = 'r';
    let mut walked = 0;
    for _ in input.chars() {
        for i in 0..6 {
            let index: i32 = *code_map.get(&current).unwrap() - i;
            let optimal = code[index.rem_euclid(6) as usize];
            let left= *amount.get(&optimal).unwrap();
            if left > 0 {
                walked += 6 - i;
                amount.entry(optimal).and_modify(|x| *x -= 1);
                current = optimal;
                break;
            }
        }
    }
    return walked;
}
