pub mod parts;

#[cfg(test)]
mod test {
    use crate::parts::part1::*;
    use crate::parts::part2::*;

    #[test]
    fn test_part1() {
        let input = "roygbv";
        let result = 11;
        assert_eq!(part1(input), result);
        let input = "vbgyor";
        let result = 30;
        assert_eq!(part1(input), result);
        let input = "vvvvvv";
        let result = 35;
        assert_eq!(part1(input), result);
    }

    #[test]
    fn test_part2() {
        let input = "vrvbvg";
        let result = 33;
        assert_eq!(part2(input), result);
        let input = "groovyyoyo";
        let result = 55;
        assert_eq!(part2(input), result);
        let input = "roygbvroygbvroygbv";
        let result = 103;
        assert_eq!(part2(input), result);
    }
}
