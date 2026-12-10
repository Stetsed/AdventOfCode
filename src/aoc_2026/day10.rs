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
            println!("{}", region_sum);
            println!("{}", sum);
            if (sum != 0) {
                sum *= region_sum;
            } else {
                sum += region_sum;
            }
        }
        sum
    } else if (part == 2) {
        0
    } else {
        panic!("Invalid part provided for day 9 {}", part);
    }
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
