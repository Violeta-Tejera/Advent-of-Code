use std::collections::HashMap;

pub fn part2(input: &str) -> i32 {
    let ids: Vec<_> = input.lines().map(|x| x.parse::<i32>().unwrap()).collect();
    let mut count = HashMap::new();
    for id in ids.iter() {
        count.entry(*id).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut ordered: Vec<_> = count.iter().collect();
    ordered.sort_by(|a,b| a.1.cmp(b.1));
    return *ordered[0].0 * *ordered[1].0 * *ordered[2].0;
}
