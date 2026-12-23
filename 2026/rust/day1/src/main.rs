mod parts;
use crate::parts::part1::*;
use crate::parts::part2::*;

fn main() {
    let input = include_str!("../../data/input_1.txt");
    println!("PART 1: {}", part1(input));
    println!("PART 2: {}", part2(input));
}
