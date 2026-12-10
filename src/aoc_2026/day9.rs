#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum GridOption {
    Vertical = 2,
    Horizontal = 3,
    RightDown = 5,
    LeftDown = 7,
    RightUp = 11,
    LeftUp = 13,
    Obstructed = 17,
    Empty = 19, // Damaged
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn inverse(&self) -> Direction {
        match *self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

impl GridOption {
    /// Turns the GridOption into a set of 2 directions that match both it's in and out directions,
    /// returns none in a case where a node doesn't have a direction
    fn directions(&self) -> Option<[Direction; 2]> {
        match *self {
            GridOption::Vertical => Some([Direction::Up, Direction::Down]),
            GridOption::Horizontal => Some([Direction::Left, Direction::Right]),
            GridOption::RightDown => Some([Direction::Right, Direction::Down]),
            GridOption::LeftDown => Some([Direction::Left, Direction::Down]),
            GridOption::RightUp => Some([Direction::Right, Direction::Up]),
            GridOption::LeftUp => Some([Direction::Left, Direction::Up]),
            _ => None,
        }
    }

    /// Takes the current GridOption with the direction that is currently being come from, and
    /// provides the next GridOption that is valid for this direction. If there is no further valid
    /// direction this will return None
    fn next_option(&mut self, coming_from: Direction) -> Option<GridOption> {
        static DIRECTIONS: [Direction; 4] = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];

        static GRID_OPTIONS: [GridOption; 8] = [
            GridOption::Empty,
            GridOption::Vertical,
            GridOption::Horizontal,
            GridOption::RightDown,
            GridOption::LeftDown,
            GridOption::RightUp,
            GridOption::LeftUp,
            GridOption::Obstructed,
        ];

        let index_current_option = GRID_OPTIONS.binary_search(self).unwrap();

        GRID_OPTIONS
            .iter()
            .copied()
            .skip(index_current_option + 1)
            .find(|x| {
                x.directions()
                    .is_some_and(|d| d.contains(&coming_from.inverse()))
            })
    }
}

pub fn run(part: i64, input: &str) -> i64 {
    let mut grid: Vec<Vec<GridOption>> = Vec::new();
    for line in input.trim().lines() {
        let mut grid_line: Vec<GridOption> = Vec::new();
        for c in line.trim().chars() {
            grid_line.push(match c {
                '#' => GridOption::Obstructed,
                '.' => GridOption::Empty,
                '|' => GridOption::Vertical,
                '-' => GridOption::Horizontal,
                'F' => GridOption::RightDown,
                '7' => GridOption::LeftDown,
                'L' => GridOption::RightUp,
                'J' => GridOption::LeftUp,
                _ => {
                    panic!("Invalid charachter provided!")
                }
            });
        }
        grid.push(grid_line);
    }
    if (part == 1) {
        fill_free_places(&mut grid);
        calculate_print_time(grid)
    } else if (part == 2) {
        fill_free_places(&mut grid);
        print_grid_mapped(&grid);
        0
    } else {
        panic!("Invalid part provided for day 9 {}", part);
    }
}

fn brain_area(grid: &mut [Vec<GridOption>]) {
    // We want to make sure we do not connect back to a place next to where we started
    // So we start walking, going right first, we make sure whatever we are walking is not illegal,
    // if something is above or below that goes down or up then we know one of those has to connect,
    // if we ever find that we have traced back to our origin, we roll back to the last place we
    // moved.

    let start_location = grid[0][0];
    let visited_nodes: Vec<(i64, i64, GridOption)> = Vec::new();
    // We go right (+X)
    // We go down(+Y)
    // We go left(-X)
    // We go up(-Y)

    let mut current_location = start_location;
    let mut coming_from = Direction::Left;

    loop {}
}

fn fill_free_places(grid: &mut [Vec<GridOption>]) {
    let mut changed_something_in_cycle = true;
    let grid_length = grid.len() - 1;
    if (grid[0][0] == GridOption::Empty) {
        grid[0][0] = GridOption::RightDown;
    }
    if (grid[0][grid_length] == GridOption::Empty) {
        grid[0][grid_length] = GridOption::LeftDown;
    }
    if (grid[grid_length][0] == GridOption::Empty) {
        grid[grid_length][0] = GridOption::RightUp;
    }
    if (grid[grid_length][grid_length] == GridOption::Empty) {
        grid[grid_length][grid_length] = GridOption::LeftUp;
    }
    while (changed_something_in_cycle) {
        changed_something_in_cycle = false;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if (grid[y][x] == GridOption::Empty) {
                    let mut connections: [bool; 4] = [false; 4];
                    let mut connection_exists: [bool; 4] = [false; 4];
                    let mut connections_count = 0;
                    let mut connections_exist_count = 0;
                    if (y > 0) {
                        if let Some(up) = grid.get(y - 1) {
                            if let Some(up) = up.get(x) {
                                if let Some(directions) = up.directions() {
                                    if directions.contains(&Direction::Down) {
                                        connections[0] = true;
                                        connections_count += 1;
                                    }
                                }
                                if (*up != GridOption::Obstructed
                                    && *up != GridOption::LeftUp
                                    && *up != GridOption::RightUp
                                    && *up != GridOption::Horizontal)
                                {
                                    connection_exists[0] = true;
                                    connections_exist_count += 1;
                                }
                            }
                        }
                    }
                    if (x > 0) {
                        if let Some(left) = grid.get(y) {
                            if let Some(left) = left.get(x - 1) {
                                if let Some(directions) = left.directions() {
                                    if directions.contains(&Direction::Right) {
                                        connections[1] = true;
                                        connections_count += 1;
                                    }
                                }
                                if (*left != GridOption::Obstructed
                                    && *left != GridOption::LeftDown
                                    && *left != GridOption::LeftUp
                                    && *left != GridOption::Vertical)
                                {
                                    connection_exists[1] = true;
                                    connections_exist_count += 1;
                                }
                            }
                        }
                    }
                    if let Some(right) = grid.get(y) {
                        if let Some(right) = right.get(x + 1) {
                            if let Some(directions) = right.directions() {
                                if directions.contains(&Direction::Left) {
                                    connections[2] = true;
                                    connections_count += 1;
                                }
                            }
                            if (*right != GridOption::Obstructed
                                && *right != GridOption::RightUp
                                && *right != GridOption::RightDown
                                && *right != GridOption::Vertical)
                            {
                                connection_exists[2] = true;
                                connections_exist_count += 1;
                            }
                        }
                    }
                    if let Some(down) = grid.get(y + 1) {
                        if let Some(down) = down.get(x) {
                            if let Some(directions) = down.directions() {
                                if directions.contains(&Direction::Up) {
                                    connections[3] = true;
                                    connections_count += 1;
                                }
                            }
                            if (*down != GridOption::Obstructed
                                && *down != GridOption::LeftDown
                                && *down != GridOption::RightDown
                                && *down != GridOption::Horizontal)
                            {
                                connection_exists[3] = true;
                                connections_exist_count += 1;
                            }
                        }
                    }

                    if (connections_count == 2) {
                        if (connections[0] && connections[1]) {
                            grid[y][x] = GridOption::LeftUp;
                            changed_something_in_cycle = true;
                        } else if (connections[0] && connections[2]) {
                            grid[y][x] = GridOption::RightUp;
                            changed_something_in_cycle = true;
                        } else if (connections[0] && connections[3]) {
                            grid[y][x] = GridOption::Vertical;
                            changed_something_in_cycle = true;
                        } else if (connections[1] && connections[2]) {
                            grid[y][x] = GridOption::Horizontal;
                            changed_something_in_cycle = true;
                        } else if (connections[1] && connections[3]) {
                            grid[y][x] = GridOption::LeftDown;
                            changed_something_in_cycle = true;
                        } else if (connections[2] && connections[3]) {
                            grid[y][x] = GridOption::RightDown;
                            changed_something_in_cycle = true;
                        }
                    } else if (connections_exist_count == 2) {
                        if (connection_exists[0] && connection_exists[1]) {
                            grid[y][x] = GridOption::LeftUp;
                            changed_something_in_cycle = true;
                        } else if (connection_exists[0] && connection_exists[2]) {
                            grid[y][x] = GridOption::RightUp;
                            changed_something_in_cycle = true;
                        } else if (connection_exists[0] && connection_exists[3]) {
                            grid[y][x] = GridOption::Vertical;
                            changed_something_in_cycle = true;
                        } else if (connection_exists[1] && connection_exists[2]) {
                            grid[y][x] = GridOption::Horizontal;
                            changed_something_in_cycle = true;
                        } else if (connection_exists[1] && connection_exists[3]) {
                            grid[y][x] = GridOption::LeftDown;
                            changed_something_in_cycle = true;
                        } else if (connection_exists[2] && connection_exists[3]) {
                            grid[y][x] = GridOption::RightDown;
                            changed_something_in_cycle = true;
                        }
                    }
                }
            }
        }
    }
}

fn print_grid_mapped(grid: &[Vec<GridOption>]) {
    for (y, a) in grid.iter().enumerate() {
        for (x, b) in a.iter().enumerate() {
            let charachter = match b {
                GridOption::Obstructed => '#',
                GridOption::Empty => '.',
                GridOption::Vertical => '|',
                GridOption::Horizontal => '-',
                GridOption::RightDown => 'F',
                GridOption::LeftDown => '7',
                GridOption::RightUp => 'L',
                GridOption::LeftUp => 'J',
            };
            print!("{}", charachter);
        }
        println!("");
    }
}

fn calculate_print_time(grid: Vec<Vec<GridOption>>) -> i64 {
    let mut print_time = 0;
    for (y, a) in grid.iter().enumerate() {
        for (x, b) in a.iter().enumerate() {
            match b {
                GridOption::Vertical => {
                    print_time += 2 * (1 + y + 1000 * x);
                }
                GridOption::Horizontal => {
                    print_time += 3 * (1 + y + 1000 * x);
                }
                GridOption::RightDown => {
                    print_time += 5 * (1 + y + 1000 * x);
                }
                GridOption::LeftDown => {
                    print_time += 7 * (1 + y + 1000 * x);
                }
                GridOption::RightUp => {
                    print_time += 11 * (1 + y + 1000 * x);
                }
                GridOption::LeftUp => {
                    print_time += 13 * (1 + y + 1000 * x);
                }
                _ => {}
            };
        }
    }
    print_time as i64
}
