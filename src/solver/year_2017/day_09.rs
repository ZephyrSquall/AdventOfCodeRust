use crate::solver::AdventOfCode;

pub const SOLVER: AdventOfCode = AdventOfCode {
    year: 2017,
    day: 9,
    title: "Stream Processing",
    part_solvers: &[&solve_1, &solve_2],
};

fn solve_1(input: &str) -> u32 {
    let mut score: u32 = 0;
    let mut level: u32 = 0;
    let mut is_inside_garbage = false;

    let mut iter = input.chars();

    while let Some(char) = iter.next() {
        if is_inside_garbage {
            match char {
                '>' => {
                    is_inside_garbage = false;
                }
                '!' => {
                    // Call next() on the iterator and ignore the value to skip the next character.
                    iter.next();
                }
                _ => {}
            }
        } else {
            match char {
                '{' => {
                    level += 1;
                    score += level;
                }
                '}' => {
                    level -= 1;
                }
                '<' => {
                    is_inside_garbage = true;
                }
                _ => {}
            }
        }
    }

    score
}

fn solve_2(input: &str) -> u32 {
    let mut garbage_count: u32 = 0;
    let mut is_inside_garbage = false;

    let mut iter = input.chars();

    while let Some(char) = iter.next() {
        if is_inside_garbage {
            match char {
                '>' => {
                    is_inside_garbage = false;
                }
                '!' => {
                    // Call next() on the iterator and ignore the value to skip the next character.
                    iter.next();
                }
                _ => {
                    garbage_count += 1;
                }
            }
        } else if char == '<' {
            is_inside_garbage = true;
        }
    }

    garbage_count
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example1_1() {
        assert_eq!(solve_1("{}"), 1);
    }
    #[test]
    fn example1_2() {
        assert_eq!(solve_1("{{{}}}"), 6);
    }
    #[test]
    fn example1_3() {
        assert_eq!(solve_1("{{},{}}"), 5);
    }
    #[test]
    fn example1_4() {
        assert_eq!(solve_1("{{{},{},{{}}}}"), 16);
    }
    #[test]
    fn example1_5() {
        assert_eq!(solve_1("{<a>,<a>,<a>,<a>}"), 1);
    }
    #[test]
    fn example1_6() {
        assert_eq!(solve_1("{{<ab>},{<ab>},{<ab>},{<ab>}}"), 9);
    }
    #[test]
    fn example1_7() {
        assert_eq!(solve_1("{{<!!>},{<!!>},{<!!>},{<!!>}}"), 9);
    }
    #[test]
    fn example1_8() {
        assert_eq!(solve_1("{{<a!>},{<a!>},{<a!>},{<ab>}}"), 3);
    }

    #[test]
    fn example2_1() {
        assert_eq!(solve_2("<>"), 0);
    }
    #[test]
    fn example2_2() {
        assert_eq!(solve_2("<random characters>"), 17);
    }
    #[test]
    fn example2_3() {
        assert_eq!(solve_2("<<<<>"), 3);
    }
    #[test]
    fn example2_4() {
        assert_eq!(solve_2("<{!>}>"), 2);
    }
    #[test]
    fn example2_5() {
        assert_eq!(solve_2("<!!>"), 0);
    }
    #[test]
    fn example2_6() {
        assert_eq!(solve_2("<!!!>>"), 0);
    }
    #[test]
    fn example2_7() {
        assert_eq!(solve_2("<{o\"i!a,<{i<a>"), 10);
    }
}
