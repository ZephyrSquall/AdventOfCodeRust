use crate::solver::AdventOfCode;

pub const SOLVER: AdventOfCode = AdventOfCode {
    year: 2026,
    day: 2,
    title: "Fulminating Farmland",
    part_solvers: &[&solve_1],
};

fn solve_1(input: &str) -> i16 {
    let mut distance = 0;
    let mut waypoint = Waypoint::Red;

    for next_waypoint in input.chars().map(Waypoint::new) {
        distance += waypoint.distance_to_next(next_waypoint);
        waypoint = next_waypoint;
    }

    distance
}

#[derive(Clone, Copy)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    fn new(waypoint_char: char) -> Waypoint {
        match waypoint_char {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Invalid waypoint_char"),
        }
    }

    fn distance_to_next(self, next: Waypoint) -> i16 {
        let mut distance = next as i16 - self as i16;
        if distance <= 0 {
            distance += 6;
        }
        distance
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example1_1() {
        assert_eq!(solve_1("obbvb"), 16);
    }
    #[test]
    fn example1_2() {
        assert_eq!(solve_1("roygbv"), 11);
    }
    #[test]
    fn example1_3() {
        assert_eq!(solve_1("vbgyor"), 30);
    }
    #[test]
    fn example1_4() {
        assert_eq!(solve_1("vvvvvv"), 35);
    }
}
