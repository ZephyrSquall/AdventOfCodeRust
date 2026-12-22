use crate::solver::{AdventOfCode, Solution};

pub const SOLVER: AdventOfCode = AdventOfCode {
    year: 2023,
    day: 10,
    title: "Pipe Maze",
    part_solvers: &[solve_1, solve_2],
};

#[derive(Clone, Copy)]
enum Direction {
    North,
    East,
    South,
    West,
}

enum Turn {
    Left,
    Straight,
    Right,
}

#[derive(Clone, Copy)]
enum PipeShape {
    Vertical,
    Horizontal,
    NorthEast,
    NorthWest,
    SouthWest,
    SouthEast,
    Ground,
}
impl PipeShape {
    fn new(character: char) -> PipeShape {
        match character {
            '|' => PipeShape::Vertical,
            '-' => PipeShape::Horizontal,
            'L' => PipeShape::NorthEast,
            'J' => PipeShape::NorthWest,
            '7' => PipeShape::SouthWest,
            'F' => PipeShape::SouthEast,
            '.' => PipeShape::Ground,
            _ => panic!("Invalid pipe character"),
        }
    }

    fn next_direction_and_turn(self, incoming_direction: Direction) -> (Direction, Turn) {
        // Simplifying this match statement by combining arms that lead to the same result would
        // make it more confusing, as it would prevent identical pipe shapes from being listed next
        // to each other.
        #[allow(clippy::match_same_arms)]
        match (self, incoming_direction) {
            (PipeShape::Vertical, Direction::North) => (Direction::North, Turn::Straight),
            (PipeShape::Vertical, Direction::South) => (Direction::South, Turn::Straight),
            (PipeShape::Horizontal, Direction::East) => (Direction::East, Turn::Straight),
            (PipeShape::Horizontal, Direction::West) => (Direction::West, Turn::Straight),
            (PipeShape::NorthEast, Direction::South) => (Direction::East, Turn::Left),
            (PipeShape::NorthEast, Direction::West) => (Direction::North, Turn::Right),
            (PipeShape::NorthWest, Direction::South) => (Direction::West, Turn::Right),
            (PipeShape::NorthWest, Direction::East) => (Direction::North, Turn::Left),
            (PipeShape::SouthWest, Direction::North) => (Direction::West, Turn::Left),
            (PipeShape::SouthWest, Direction::East) => (Direction::South, Turn::Right),
            (PipeShape::SouthEast, Direction::North) => (Direction::East, Turn::Right),
            (PipeShape::SouthEast, Direction::West) => (Direction::South, Turn::Left),
            _ => panic!("Invalid incoming direction"),
        }
    }
    fn connects_north(self) -> bool {
        matches!(
            self,
            PipeShape::Vertical | PipeShape::NorthEast | PipeShape::NorthWest
        )
    }
    fn connects_east(self) -> bool {
        matches!(
            self,
            PipeShape::Horizontal | PipeShape::NorthEast | PipeShape::SouthEast
        )
    }
    fn connects_south(self) -> bool {
        matches!(
            self,
            PipeShape::Vertical | PipeShape::SouthEast | PipeShape::SouthWest
        )
    }
    fn connects_west(self) -> bool {
        matches!(
            self,
            PipeShape::Horizontal | PipeShape::NorthWest | PipeShape::SouthWest
        )
    }
}

struct Grid {
    pipes: Vec<Vec<PipeShape>>,
    starting_x: usize,
    starting_y: usize,
}
impl Grid {
    fn new(input: &str) -> Grid {
        let mut starting_x = 0;
        let mut starting_y = 0;

        let pipes = input
            .lines()
            .enumerate()
            .map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .map(|(x, c)| {
                        if c == 'S' {
                            starting_x = x;
                            starting_y = y;
                            // This is a placeholder to be overridden later. Determining the
                            // starting space's shape requires looking at neighboring grid
                            // positions, which can't be done until the grid is fully built.
                            PipeShape::Ground
                        } else {
                            PipeShape::new(c)
                        }
                    })
                    .collect()
            })
            .collect();

        let mut grid = Grid {
            pipes,
            starting_x,
            starting_y,
        };

        // The puzzle description specifies that the starting tile has exactly two neighboring pipes
        // connecting to it, so use this to find the starting tile's shape.
        if grid
            .get_north(starting_x, starting_y)
            .is_some_and(PipeShape::connects_south)
        {
            if grid
                .get_east(starting_x, starting_y)
                .is_some_and(PipeShape::connects_west)
            {
                grid.pipes[starting_y][starting_x] = PipeShape::NorthEast;
            } else if grid
                .get_south(starting_x, starting_y)
                .is_some_and(PipeShape::connects_north)
            {
                grid.pipes[starting_y][starting_x] = PipeShape::Vertical;
            } else if grid
                .get_west(starting_x, starting_y)
                .is_some_and(PipeShape::connects_east)
            {
                grid.pipes[starting_y][starting_x] = PipeShape::NorthWest;
            }
        } else if grid
            .get_east(starting_x, starting_y)
            .is_some_and(PipeShape::connects_west)
        {
            if grid
                .get_south(starting_x, starting_y)
                .is_some_and(PipeShape::connects_north)
            {
                grid.pipes[starting_y][starting_x] = PipeShape::SouthEast;
            } else if grid
                .get_west(starting_x, starting_y)
                .is_some_and(PipeShape::connects_east)
            {
                grid.pipes[starting_y][starting_x] = PipeShape::Horizontal;
            }
        } else {
            grid.pipes[starting_y][starting_x] = PipeShape::SouthWest;
        }

        grid
    }

    fn get(&self, x: usize, y: usize) -> PipeShape {
        self.pipes[y][x]
    }
    fn get_north(&self, x: usize, y: usize) -> Option<PipeShape> {
        y.checked_sub(1).map(|y_sub| self.pipes[y_sub][x])
    }
    fn get_east(&self, x: usize, y: usize) -> Option<PipeShape> {
        self.pipes[y].get(x + 1).copied()
    }
    fn get_south(&self, x: usize, y: usize) -> Option<PipeShape> {
        self.pipes.get(y + 1).map(|grid_line| grid_line[x])
    }
    fn get_west(&self, x: usize, y: usize) -> Option<PipeShape> {
        x.checked_sub(1).map(|x_sub| self.pipes[y][x_sub])
    }
}

fn solve_1(input: &str) -> Solution {
    let grid = Grid::new(input);

    let mut x = grid.starting_x;
    let mut y = grid.starting_y;
    let mut direction = match grid.get(grid.starting_x, grid.starting_y) {
        pipe if pipe.connects_north() => Direction::North,
        pipe if pipe.connects_east() => Direction::East,
        _ => Direction::South,
    };
    let mut step_count = 0;

    // Follow the pipes from the starting position until it is reached again.
    loop {
        match direction {
            Direction::North => y -= 1,
            Direction::East => x += 1,
            Direction::South => y += 1,
            Direction::West => x -= 1,
        }
        step_count += 1;

        if x == grid.starting_x && y == grid.starting_y {
            break;
        }

        // Get only the direction; the turn only matters for part 2.
        direction = grid.get(x, y).next_direction_and_turn(direction).0;
    }

    Solution::U32(step_count / 2)
}

fn solve_2(input: &str) -> Solution {
    #[derive(Clone, PartialEq)]
    enum FillState {
        LoopPipe,
        Filled,
        Empty,
    }

    fn fill_clockwise(
        grid_fill: &mut [Vec<FillState>],
        x: usize,
        y: usize,
        outgoing_direction: Direction,
        turn: Turn,
    ) -> u32 {
        let mut filled_square_count = 0;

        match (turn, outgoing_direction) {
            (Turn::Left, Direction::North) => {
                filled_square_count += fill(grid_fill, x + 1, y);
                filled_square_count += fill(grid_fill, x, y + 1);
            }
            (Turn::Left, Direction::East) => {
                filled_square_count += fill(grid_fill, x, y + 1);
                filled_square_count += fill(grid_fill, x - 1, y);
            }
            (Turn::Left, Direction::South) => {
                filled_square_count += fill(grid_fill, x - 1, y);
                filled_square_count += fill(grid_fill, x, y - 1);
            }
            (Turn::Left, Direction::West) => {
                filled_square_count += fill(grid_fill, x, y - 1);
                filled_square_count += fill(grid_fill, x + 1, y);
            }
            (Turn::Straight, Direction::North) => filled_square_count += fill(grid_fill, x + 1, y),
            (Turn::Straight, Direction::East) => filled_square_count += fill(grid_fill, x, y + 1),
            (Turn::Straight, Direction::South) => filled_square_count += fill(grid_fill, x - 1, y),
            (Turn::Straight, Direction::West) => filled_square_count += fill(grid_fill, x, y - 1),
            (Turn::Right, _) => {}
        }

        filled_square_count
    }

    fn fill_counter_clockwise(
        grid_fill: &mut [Vec<FillState>],
        x: usize,
        y: usize,
        outgoing_direction: Direction,
        turn: Turn,
    ) -> u32 {
        let mut filled_square_count = 0;

        match (turn, outgoing_direction) {
            (Turn::Left, _) => {}
            (Turn::Straight, Direction::North) => filled_square_count += fill(grid_fill, x - 1, y),
            (Turn::Straight, Direction::East) => filled_square_count += fill(grid_fill, x, y - 1),
            (Turn::Straight, Direction::South) => filled_square_count += fill(grid_fill, x + 1, y),
            (Turn::Straight, Direction::West) => filled_square_count += fill(grid_fill, x, y + 1),
            (Turn::Right, Direction::North) => {
                filled_square_count += fill(grid_fill, x, y + 1);
                filled_square_count += fill(grid_fill, x - 1, y);
            }
            (Turn::Right, Direction::East) => {
                filled_square_count += fill(grid_fill, x - 1, y);
                filled_square_count += fill(grid_fill, x, y - 1);
            }
            (Turn::Right, Direction::South) => {
                filled_square_count += fill(grid_fill, x, y - 1);
                filled_square_count += fill(grid_fill, x + 1, y);
            }
            (Turn::Right, Direction::West) => {
                filled_square_count += fill(grid_fill, x + 1, y);
                filled_square_count += fill(grid_fill, x, y + 1);
            }
        }

        filled_square_count
    }

    fn fill(grid_fill: &mut [Vec<FillState>], x: usize, y: usize) -> u32 {
        if grid_fill[y][x] != FillState::Empty {
            return 0;
        }

        grid_fill[y][x] = FillState::Filled;
        let mut filled_square_count = 1;
        filled_square_count += fill(grid_fill, x, y - 1);
        filled_square_count += fill(grid_fill, x + 1, y);
        filled_square_count += fill(grid_fill, x, y + 1);
        filled_square_count += fill(grid_fill, x - 1, y);

        filled_square_count
    }

    // We initially don't know whether we're traversing the loop clockwise or counterclockwise. We
    // can determine this by counting turns - a clockwise loop will have four more right turns than
    // left turns, and a counterclockwise loop will have four more right turns than left turns, as
    // four turns in the same direction are required to close the loop and every other turn must be
    // matched by a turn in the opposite direction.

    let grid = Grid::new(input);
    let mut grid_fill = vec![vec![FillState::Empty; grid.pipes[0].len()]; grid.pipes.len()];

    let mut x = grid.starting_x;
    let mut y = grid.starting_y;
    let mut direction = match grid.get(grid.starting_x, grid.starting_y) {
        pipe if pipe.connects_north() => Direction::North,
        pipe if pipe.connects_east() => Direction::East,
        _ => Direction::South,
    };
    let mut right_turn_count = 0;

    // Traverse the loop once to find out what direction we're traversing in and to fill in all grid
    // spaces with the pipe.
    loop {
        match direction {
            Direction::North => y -= 1,
            Direction::East => x += 1,
            Direction::South => y += 1,
            Direction::West => x -= 1,
        }

        let turn;
        (direction, turn) = grid.get(x, y).next_direction_and_turn(direction);
        match turn {
            Turn::Left => right_turn_count -= 1,
            Turn::Straight => {}
            Turn::Right => right_turn_count += 1,
        }
        grid_fill[y][x] = FillState::LoopPipe;

        if x == grid.starting_x && y == grid.starting_y {
            break;
        }
    }

    let is_clockwise = match right_turn_count {
        -4 => false,
        4 => true,
        _ => panic!("Invalid right turn count"),
    };
    let mut filled_square_count = 0;
    let fill_fn = if is_clockwise {
        fill_clockwise
    } else {
        fill_counter_clockwise
    };

    // Traverse the loop again, this time starting a flood-fill on the right side of the pipe if
    // clockwise or left side if counterclockwise.
    loop {
        match direction {
            Direction::North => y -= 1,
            Direction::East => x += 1,
            Direction::South => y += 1,
            Direction::West => x -= 1,
        }

        let turn;
        (direction, turn) = grid.get(x, y).next_direction_and_turn(direction);
        // Bound checks are not necessary as squares inside the loop are guaranteed to be within the
        // bounds of the grid.
        filled_square_count += fill_fn(&mut grid_fill, x, y, direction, turn);

        if x == grid.starting_x && y == grid.starting_y {
            break;
        }
    }

    Solution::U32(filled_square_count)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example1_1() {
        assert_eq!(
            solve_1(
                "\
-L|F7
7S-7|
L|7||
-L-J|
L|-JF"
            ),
            Solution::U8(4)
        );
    }
    #[test]
    fn example1_2() {
        assert_eq!(
            solve_1(
                "\
7-F7-
.FJ|7
SJLL7
|F--J
LJ.LJ"
            ),
            Solution::U8(8)
        );
    }

    #[test]
    fn example2_1() {
        assert_eq!(
            solve_2(
                "\
...........
.S-------7.
.|F-----7|.
.||.....||.
.||.....||.
.|L-7.F-J|.
.|..|.|..|.
.L--J.L--J.
..........."
            ),
            Solution::U8(4)
        );
    }
    #[test]
    fn example2_2() {
        assert_eq!(
            solve_2(
                "\
..........
.S------7.
.|F----7|.
.||....||.
.||....||.
.|L-7F-J|.
.|..||..|.
.L--JL--J.
.........."
            ),
            Solution::U8(4)
        );
    }
    #[test]
    fn example2_3() {
        assert_eq!(
            solve_2(
                "\
.F----7F7F7F7F-7....
.|F--7||||||||FJ....
.||.FJ||||||||L7....
FJL7L7LJLJ||LJ.L-7..
L--J.L7...LJS7F-7L7.
....F-J..F7FJ|L7L7L7
....L7.F7||L7|.L7L7|
.....|FJLJ|FJ|F7|.LJ
....FJL-7.||.||||...
....L---J.LJ.LJLJ..."
            ),
            Solution::U8(8)
        );
    }
    #[test]
    fn example2_4() {
        assert_eq!(
            solve_2(
                "\
FF7FSF7F7F7F7F7F---7
L|LJ||||||||||||F--J
FL-7LJLJ||||||LJL-77
F--JF--7||LJLJ7F7FJ-
L---JF-JLJ.||-FJLJJ7
|F|F-JF---7F7-L7L|7|
|FFJF7L7F-JF7|JL---7
7-L-JL7||F7|L7F-7F7|
L.L7LFJ|||||FJL7||LJ
L7JLJL-JLJLJL--JLJ.L"
            ),
            Solution::U8(10)
        );
    }
}
