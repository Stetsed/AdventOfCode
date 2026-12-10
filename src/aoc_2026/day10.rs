use crate::aoc_2026::day10::GridOption::Robot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum GridOption {
    Path = 2,
    Crystal = 3,
    Robot = 5,
    Shelter = 7,
}

pub fn run(part: i64, input: &str) -> i64 {
    let mut regions: Vec<Vec<Vec<GridOption>>> = Vec::new();
    let mut grid: Vec<Vec<GridOption>> = Vec::new();
    regions.push(grid);
    for line in input.lines() {
        if line.len() > 1 {
            let mut grid_line: Vec<GridOption> = Vec::new();

            for c in line.trim().chars() {
                grid_line.push(match c {
                    '#' => GridOption::Crystal,
                    '.' => GridOption::Path,
                    '@' => GridOption::Robot,
                    'S' => GridOption::Shelter,
                    _ => {
                        panic!("Invalid charachter provided!")
                    }
                });
            }
            let region_len = regions.len();
            regions[region_len - 1].push(grid_line);
        } else {
            grid = Vec::new();
            regions.push(grid);
        }
    }

    if (part == 1) {
        let mut sum: i64 = 0;
        for region in regions {
            let result = breath_first_search(&region) as i64;
            if (sum != 0) {
                sum *= result;
            } else {
                sum += result
            }
        }
        sum
    } else if (part == 2) {
        0
    } else {
        panic!("Invalid part provided for day 9 {}", part);
    }
}

fn breath_first_search(grid: &[Vec<GridOption>]) -> i32 {
    let mut robots: Vec<(usize, usize)> = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, spot) in row.iter().enumerate() {
            if (*spot == GridOption::Robot) {
                robots.push((y, x));
            }
        }
    }

    let mut region_steps = 0;
    for robot in robots {
        let mut been: Vec<(usize, usize)> = vec![robot];
        let mut currently_checking: Vec<(usize, usize)> = vec![robot];
        let mut next_checking_round: Vec<(usize, usize)> = vec![robot];
        let mut found_shelter = false;
        let mut steps_done = 0;
        let mut movement = false;
        loop {
            movement = false;
            currently_checking = next_checking_round.clone();
            next_checking_round.clear();
            for position in currently_checking {
                if (is_valid_next_step(grid, (position.0 + 1, position.1), &been)) {
                    next_checking_round.push((position.0 + 1, position.1));
                    been.push((position.0 + 1, position.1));
                    movement = true;
                }
                if (is_valid_next_step(grid, (position.0 - 1, position.1), &been)) {
                    next_checking_round.push((position.0 - 1, position.1));
                    been.push((position.0 - 1, position.1));
                    movement = true;
                }
                if (is_valid_next_step(grid, (position.0, position.1 + 1), &been)) {
                    next_checking_round.push((position.0, position.1 + 1));
                    been.push((position.0, position.1 + 1));
                    movement = true;
                }
                if (is_valid_next_step(grid, (position.0, position.1 - 1), &been)) {
                    next_checking_round.push((position.0, position.1 - 1));
                    been.push((position.0, position.1 - 1));
                    movement = true;
                }
            }
            steps_done += 1;

            for step in &next_checking_round {
                if (grid[step.0][step.1] == GridOption::Shelter) {
                    found_shelter = true;
                }
            }

            if (!movement) {
                panic!("Cycle is just looping with no movement");
            }
            if (found_shelter) {
                break;
            }
        }
        region_steps += steps_done;
    }
    println!("{}", region_steps);
    region_steps
}

fn is_valid_next_step(
    grid: &[Vec<GridOption>],
    position: (usize, usize),
    been: &[(usize, usize)],
) -> bool {
    (grid[position.0][position.1] == GridOption::Path
        || grid[position.0][position.1] == GridOption::Shelter)
        && !been.contains(&position)
}

fn print_grid_mapped(grid: &[Vec<GridOption>]) {
    for (y, a) in grid.iter().enumerate() {
        for (x, b) in a.iter().enumerate() {
            let charachter = match b {
                GridOption::Crystal => '#',
                GridOption::Path => '.',
                GridOption::Robot => '@',
                GridOption::Shelter => 'S',
            };
            print!("{}", charachter);
        }
        println!("");
    }
}
