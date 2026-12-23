#[cfg(test)]
mod test {
    use day1::parts::part1::*;

    #[test]
    fn test_part1() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let result = 186276;
        assert_eq!(part1(input), result);
    }
}
