#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum GridOption {
    Obstructed,
    Empty, // Damaged
    Vertical,
    Horizontal,
    RightDown,
    LeftDown,
    RightUp,
    LeftUp,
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
    return stupid_brute_force(grid);
}

fn stupid_brute_force(mut grid: Vec<Vec<GridOption>>) -> i64 {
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
                                if (*up == GridOption::RightDown
                                    || *up == GridOption::LeftDown
                                    || *up == GridOption::Vertical)
                                {
                                    connections[0] = true;
                                    connections_count += 1;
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
                                if (*left == GridOption::RightDown
                                    || *left == GridOption::RightUp
                                    || *left == GridOption::Horizontal)
                                {
                                    connections[1] = true;
                                    connections_count += 1;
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
                            if (*right == GridOption::LeftDown
                                || *right == GridOption::LeftUp
                                || *right == GridOption::Horizontal)
                            {
                                connections[2] = true;
                                connections_count += 1;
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
                            if (*down == GridOption::LeftUp
                                || *down == GridOption::RightUp
                                || *down == GridOption::Vertical)
                            {
                                connections[3] = true;
                                connections_count += 1;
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
                            println!("hit2 {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        } else if (connections[0] && connections[2]) {
                            grid[y][x] = GridOption::RightUp;
                            println!("hit3 {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        } else if (connections[0] && connections[3]) {
                            grid[y][x] = GridOption::Vertical;
                            println!("hit4 {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        } else if (connections[1] && connections[2]) {
                            grid[y][x] = GridOption::Horizontal;
                            println!("hit5 {} {}", y, x);
                            changed_something_in_cycle = true;
                        } else if (connections[1] && connections[3]) {
                            grid[y][x] = GridOption::LeftDown;
                            println!("hit6 {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        } else if (connections[2] && connections[3]) {
                            grid[y][x] = GridOption::RightDown;
                            println!("hit1 {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        }
                    } else if (connections_exist_count == 2) {
                        if (connection_exists[0] && connection_exists[1]) {
                            grid[y][x] = GridOption::LeftUp;
                            println!("hit2a {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        } else if (connection_exists[0] && connection_exists[2]) {
                            grid[y][x] = GridOption::RightUp;
                            println!("hit3a {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        } else if (connection_exists[0] && connection_exists[3]) {
                            grid[y][x] = GridOption::Vertical;
                            println!("hit4a {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        } else if (connection_exists[1] && connection_exists[2]) {
                            grid[y][x] = GridOption::Horizontal;
                            println!("hit5a {} {}", y, x);
                            changed_something_in_cycle = true;
                        } else if (connection_exists[1] && connection_exists[3]) {
                            grid[y][x] = GridOption::LeftDown;
                            println!("hit6a {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        } else if (connection_exists[2] && connection_exists[3]) {
                            grid[y][x] = GridOption::RightDown;
                            println!("hit1a {} {} {:?}", y, x, grid[y][x]);
                            changed_something_in_cycle = true;
                        }
                    }
                    if (y == 0 && x == 1) {
                        println!(
                            "Hello? {} {} {:?} {:?} {:?}",
                            y, x, grid[y][x], connection_exists, connections
                        );
                        println!("Hello? {:?} {:?}", grid[y][x - 1], grid[y + 1][x]);
                    }
                }
            }
        }
    }
    let mut print_time = 0;
    for (y, a) in grid.iter().enumerate() {
        for (x, b) in a.iter().enumerate() {
            let charachter = match b {
                GridOption::Obstructed => '#',
                GridOption::Empty => '.',
                GridOption::Vertical => {
                    print_time += 2 * (1 + y + 1000 * x);
                    '|'
                }
                GridOption::Horizontal => {
                    print_time += 3 * (1 + y + 1000 * x);
                    '-'
                }
                GridOption::RightDown => {
                    print_time += 5 * (1 + y + 1000 * x);
                    'F'
                }
                GridOption::LeftDown => {
                    print_time += 7 * (1 + y + 1000 * x);
                    '7'
                }
                GridOption::RightUp => {
                    print_time += 11 * (1 + y + 1000 * x);
                    'L'
                }
                GridOption::LeftUp => {
                    print_time += 13 * (1 + y + 1000 * x);
                    'J'
                }
            };
        }
    }
    return print_time as i64;
}
