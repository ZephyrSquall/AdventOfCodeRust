use crate::solver::{AdventOfCode, Solution};
use itertools::Itertools;
use rustc_hash::FxHashMap;

pub const SOLVER: AdventOfCode = AdventOfCode {
    year: 2026,
    day: 1,
    title: "Dusty Shed",
    part_solvers: &[solve_1, solve_2],
};

fn solve_1(input: &str) -> Solution {
    let number_occurrences = get_number_occurrences(input);

    let most_common_ids_product = number_occurrences
        .into_iter()
        .k_largest_by_key(3, |n| n.1)
        .map(|x| x.0)
        .reduce(|acc, e| acc * e)
        .expect("number_occurrences should have at least one entry");

    Solution::U32(most_common_ids_product)
}

fn solve_2(input: &str) -> Solution {
    let number_occurrences = get_number_occurrences(input);

    let least_common_ids_product = number_occurrences
        .into_iter()
        .k_smallest_by_key(3, |n| n.1)
        .map(|x| x.0)
        .reduce(|acc, e| acc * e)
        .expect("number_occurrences should have at least one entry");

    Solution::U32(least_common_ids_product)
}

fn get_number_occurrences(input: &str) -> FxHashMap<u32, i32> {
    let mut number_occurrences = FxHashMap::default();

    for line in input.lines() {
        let number = line.parse().expect("line should be a valid number");

        number_occurrences
            .entry(number)
            .and_modify(|e| *e += 1)
            .or_insert(1);
    }

    number_occurrences
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example1_1() {
        assert_eq!(
            solve_1(
                "\
57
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
76"
            ),
            Solution::U32(186_276)
        );
    }

    #[test]
    fn example2_1() {
        assert_eq!(
            solve_2(
                "\
57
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
76"
            ),
            Solution::U32(193_050)
        );
    }
}
