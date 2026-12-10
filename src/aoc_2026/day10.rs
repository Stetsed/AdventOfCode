use crate::{
    aoc_2026::day10::GridOption::Robot,
    helper::graph::{Graph, Node},
};
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum GridOption {
    Path = 2,
    Crystal = 3,
    Robot = 5,
    Shelter = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Into<String> for GridOption {
    fn into(self) -> String {
        format!("{:?}", self)
    }
}

fn grid_to_graph<T>(grid: &[Vec<T>], exclude: &[T]) -> Graph
where
    T: Into<String> + std::clone::Clone + std::cmp::PartialEq,
{
    let mut graph = Graph::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, spot) in row.iter().enumerate() {
            if (!exclude.contains(spot)) {
                let mut connections: Vec<String> = vec![];
                if (x > 0) {
                    if (!exclude.contains(&grid[y][x - 1])) {
                        connections.push(format!("{}_{}", y, x - 1));
                    }
                }
                if (x < row.len() - 1) {
                    if (!exclude.contains(&grid[y][x + 1])) {
                        connections.push(format!("{}_{}", y, x + 1));
                    }
                }
                if (y > 0) {
                    if (!exclude.contains(&grid[y - 1][x])) {
                        connections.push(format!("{}_{}", y - 1, x));
                    }
                }
                if (y < grid.len() - 1) {
                    if (!exclude.contains(&grid[y + 1][x])) {
                        connections.push(format!("{}_{}", y + 1, x));
                    }
                }
                graph.create_node(format!("{}_{}", y, x), Some(&connections));
            }
        }
    }
    graph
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
            let mut region_sum: i64 = 0;
            let graph = grid_to_graph(&region, &[GridOption::Crystal]);
            for y_robot in 0..region.len() {
                for x_robot in 0..region[y_robot].len() {
                    if (region[y_robot][x_robot] == GridOption::Robot) {
                        for y_shelter in 0..region.len() {
                            for x_shelter in 0..region[y_robot].len() {
                                if (region[y_shelter][x_shelter] == GridOption::Shelter) {
                                    let search = graph.bfs(
                                        &format!("{}_{}", y_robot, x_robot),
                                        &format!("{}_{}", y_shelter, x_shelter),
                                    );
                                    if let Ok(search) = search {
                                        region_sum += search.len() as i64 - 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if (sum != 0) {
                sum *= region_sum;
            } else {
                sum += region_sum;
            }
        }
        sum
    } else if (part == 2) {
        // 1. Calculate the current combined distance to the end
        // 2. Run each direction operation, and after each of them calc it again
        // 3. Pick the one that has the least amount of steps
        //
        // FIXME: This doesn't work because there might be a case where the path to get to the end
        // might involve making an at first sub-optimal move, so entire method has to be changed.
        // Leaving this for now, might come back. Not sure how to fix it honestly so for now.. meh.
        // Simply not allowing it to make any such moves doesnt work as some are required, so not
        // sure what the actual fix would be.
        return 0;
        for mut region in regions {
            let mut moves: Vec<Direction> = Vec::new();
            let graph = grid_to_graph(&region, &[GridOption::Crystal]);
            let mut region_combos = calculate_shelter_graph_combos(&region, &graph);
            let mut region_sum: Vec<i64> = calculate_region_list(&region, &graph, &region_combos);
            while (region_sum.iter().sum::<i64>() > 3) {
                region_sum = calculate_region_list(&region, &graph, &region_combos);
                static DIRECTIONS: [Direction; 4] = [
                    Direction::Up,
                    Direction::Down,
                    Direction::Left,
                    Direction::Right,
                ];

                let mut best_direction_options: Option<(Direction, Vec<i64>)> = None;
                for direction in DIRECTIONS {
                    let mut temp_region = region.clone();
                    let mut temp_combos = region_combos.clone();
                    let mut modified_combos = Vec::new();
                    for position_combo in temp_combos {
                        let move_a = checked_move(
                            &mut temp_region,
                            (position_combo.0, position_combo.1),
                            direction,
                        );
                        modified_combos.push((
                            move_a.0,
                            move_a.1,
                            position_combo.2,
                            position_combo.3,
                        ));
                    }
                    let direction_sum =
                        calculate_region_list(&temp_region, &graph, &modified_combos);
                    if (all_lower_or_equal(&region_sum, &direction_sum)
                        && region_sum != direction_sum)
                    {
                        if (best_direction_options.is_some()) {
                            if (best_direction_options
                                .clone()
                                .unwrap()
                                .1
                                .iter()
                                .sum::<i64>()
                                > direction_sum.iter().sum::<i64>())
                            {
                                best_direction_options = Some((direction, direction_sum));
                            }
                        } else {
                            best_direction_options = Some((direction, direction_sum));
                        }
                    }
                }

                if let Some(sum) = best_direction_options {
                    println!(
                        "A shift has been made to the {:?} which reduces the sum from {:?} to {:?}",
                        sum.0, region_sum, sum.1
                    );
                    print_grid_mapped(&region);
                    let mut modified_combos = Vec::new();
                    for position_combo in region_combos.clone() {
                        let move_a =
                            checked_move(&mut region, (position_combo.0, position_combo.1), sum.0);
                        modified_combos.push((
                            move_a.0,
                            move_a.1,
                            position_combo.2,
                            position_combo.3,
                        ));
                    }

                    region_sum = calculate_region_list(&region, &graph, &modified_combos);
                    region_combos = modified_combos.clone();
                    moves.push(sum.0);
                } else {
                    panic!("No better position could be found");
                }
            }
            println!("{:?}", moves);
        }

        0
    } else {
        panic!("Invalid part provided for day 9 {}", part);
    }
}

fn all_lower_or_equal(before: &[i64], after: &[i64]) -> bool {
    for (a, b) in before.iter().enumerate() {
        if (!(*b >= after[a])) {
            return false;
        }
    }
    true
}

fn calculate_shelter_graph_combos(
    region: &[Vec<GridOption>],
    graph: &Graph,
) -> Vec<(usize, usize, usize, usize)> {
    let mut combos: Vec<(usize, usize, usize, usize)> = vec![];
    for y_robot in 0..region.len() {
        for x_robot in 0..region[y_robot].len() {
            if (region[y_robot][x_robot] == GridOption::Robot) {
                for y_shelter in 0..region.len() {
                    for x_shelter in 0..region[y_robot].len() {
                        if (region[y_shelter][x_shelter] == GridOption::Shelter) {
                            let search = graph.bfs(
                                &format!("{}_{}", y_robot, x_robot),
                                &format!("{}_{}", y_shelter, x_shelter),
                            );
                            if let Ok(search) = search {
                                combos.push((y_robot, x_robot, y_shelter, x_shelter));
                            }
                        }
                    }
                }
            }
        }
    }
    combos
}

fn calculate_region_list(
    region: &[Vec<GridOption>],
    graph: &Graph,
    combos: &[(usize, usize, usize, usize)],
) -> Vec<i64> {
    let mut sum = vec![];
    for combo in combos {
        sum.push(calculate_total_distance(
            region,
            graph,
            (combo.0, combo.1),
            (combo.2, combo.3),
        ));
    }
    sum
}

fn calculate_total_distance(
    region: &[Vec<GridOption>],
    graph: &Graph,
    from: (usize, usize),
    to: (usize, usize),
) -> i64 {
    (graph
        .bfs(
            &format!("{}_{}", from.0, from.1),
            &format!("{}_{}", to.0, to.1),
        )
        .unwrap()
        .len() as i64
        - 1)
}
fn checked_move(
    grid: &mut [Vec<GridOption>],
    from: (usize, usize),
    direction: Direction,
) -> (usize, usize) {
    let x_change: i32 = if (direction == Direction::Left) {
        -1
    } else if (direction == Direction::Right) {
        1
    } else {
        0
    };
    let y_change: i32 = if (direction == Direction::Up) {
        -1
    } else if (direction == Direction::Down) {
        1
    } else {
        0
    };
    let new_y = from.0 as i32 + y_change;
    let new_x = from.1 as i32 + x_change;
    if (new_x >= 0 && new_x < grid[0].len() as i32 && new_y >= 0 && new_y < grid.len() as i32) {
        if (grid[new_y as usize][new_x as usize] != GridOption::Crystal) {
            grid[new_y as usize][new_x as usize] = grid[from.0][from.1];
            grid[from.0][from.1] = GridOption::Path;
            return (new_y as usize, new_x as usize);
        }
    }
    from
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
