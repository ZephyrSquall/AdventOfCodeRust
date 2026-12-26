use crate::solver::AdventOfCode;

pub const SOLVER: AdventOfCode = AdventOfCode {
    year: 2026,
    day: 2,
    title: "Fulminating Farmland",
    part_solvers: &[&solve_1, &solve_2],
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

fn solve_2(input: &str) -> i16 {
    let mut red_waypoints = 0;
    let mut orange_waypoints = 0;
    let mut yellow_waypoints = 0;
    let mut green_waypoints = 0;
    let mut blue_waypoints = 0;
    let mut violet_waypoints = 0;

    for waypoint in input.chars().map(Waypoint::new) {
        match waypoint {
            Waypoint::Red => red_waypoints += 1,
            Waypoint::Orange => orange_waypoints += 1,
            Waypoint::Yellow => yellow_waypoints += 1,
            Waypoint::Green => green_waypoints += 1,
            Waypoint::Blue => blue_waypoints += 1,
            Waypoint::Violet => violet_waypoints += 1,
        }
    }

    // The instruction order that results in the furthest distance is all r's, then all v's, all
    // b's, all g's, all y's, all o's. This maximises the number of same-colour instructions that
    // give the maximum distance increase of 6, and when the colour must change, goes to the next
    // colour that is furthest away from the current colour.
    //
    // This results in each instruction increasing the distance by 6, except for the first
    // instruction of each colour other than red.
    let mut distance = 6
        * (red_waypoints
            + orange_waypoints
            + yellow_waypoints
            + green_waypoints
            + blue_waypoints
            + violet_waypoints);

    // Each instruction has been counted as 6 so far, but the first instruction of each colour
    // except red needs to actually count for a reduced amount. In most cases, subtracting 1 for
    // each of these instructions would work, as going from the previous colour to the new colour
    // traverses 5 waypoints, 1 less than the usual 6 waypoints. However, it is also possible that a
    // particular colour is completely absent from the instruction list. In this case, nothing
    // should be subtracted for that particular colour as it didn't add to the distance to begin
    // with, and the next colour after it should subtract an additional 1 because there is 1 fewer
    // colour between the previous colour and the new colour.
    let mut skipped_colors = 1;
    for waypoints in &[
        violet_waypoints,
        blue_waypoints,
        green_waypoints,
        yellow_waypoints,
        orange_waypoints,
    ] {
        if *waypoints == 0 {
            skipped_colors += 1;
        } else {
            distance -= skipped_colors;
            skipped_colors = 1;
        }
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

    #[test]
    fn example2_1() {
        assert_eq!(solve_2("rybryb"), 32);
    }
    #[test]
    fn example2_2() {
        assert_eq!(solve_2("vrvbvg"), 33);
    }
    #[test]
    fn example2_3() {
        assert_eq!(solve_2("groovyyoyo"), 55);
    }
    #[test]
    fn example2_4() {
        assert_eq!(solve_2("roygbvroygbvroygbv"), 103);
    }
}
