#[derive(Debug, Clone)]
struct Light {
    number: i64,
    connections: i64,
    connected_with: Vec<i64>,
}

use std::process::exit;

use regex::regex;

pub fn run(part: i64, input: &str) -> i64 {
    // There will only be 4 things that are connected with 4 things, the corners
    // There will only be edges which are connected via 3 things
    // Fill in from there somehow?

    let mut lights: Vec<Light> = Vec::new();
    for line in input.lines() {
        light_connection_generator(&mut lights, line);
    }

    if (part == 1) {
        // Algorithm:
        // We pick a corner which we know is a corner because it has 2 connections
        // We grab both of these connections
        // We check what square these 2 have in common, this is our next
        // We check what 2 squares this square is connected to that isn't our previous 2
        // Rinse and repeat till we hit a piece that only has 2 corners, which is our other edge

        let mut current_corner = lights.iter().find(|x| x.connections == 2).unwrap();
        let mut passed: Vec<i64> = vec![current_corner.number];

        loop {
            let temp_light: Light = Light {
                connected_with: vec![],
                number: 0,
                connections: 0,
            };
            let mut next_step_numbers: [&Light; 2] = [&temp_light, &temp_light];
            let mut number_index = 0;
            for num in &current_corner.connected_with {
                if (!passed.contains(num)) {
                    next_step_numbers[number_index] =
                        lights.iter().find(|x| x.number == *num).unwrap();
                    passed.push(next_step_numbers[number_index].number);
                    number_index += 1;
                }
            }

            for num in &next_step_numbers[0].connected_with {
                if (!passed.contains(num) && next_step_numbers[1].connected_with.contains(num)) {
                    current_corner = lights.iter().find(|x| x.number == *num).unwrap();
                    passed.push(*num);
                }
            }
            if (current_corner.connections == 2) {
                break;
            }
        }
        passed[passed.len() / 2]
    } else if (part == 2) {
        // Algorithm
        // To generate the grid we start with a corner, then we

        let mut start_number_list: Vec<i64> = Vec::new();
        for light in &lights {
            if (light.connections == 2) {
                start_number_list.push(light.number);
            }
        }
        let mut found_coord = (0, 0);
        let start_corner_number = start_number_list[0];

        for mut start_corner_number in start_number_list {
            // let mut start_corner_number = lights.iter().find(|x| x.connections == 2).unwrap().number;
            let mut passed: Vec<i64> = vec![start_corner_number];
            let mut grid: Vec<Vec<i64>> = Vec::new();
            // First line needs slightly different handling
            let mut row = vec![start_corner_number];
            grid.push(row);

            passed.push(start_corner_number);

            while let Some(light) = lights.iter().find(|x| {
                x.connections == 3
                    && x.connected_with.contains(&start_corner_number)
                    && !passed.contains(&x.number)
            }) {
                let grid_len = grid.len() - 1;
                grid[grid_len].push(light.number);
                passed.push(light.number);
                start_corner_number = light.number;
            }
            if let Some(light) = lights.iter().find(|x| {
                x.connections == 2
                    && x.connected_with.contains(&start_corner_number)
                    && !passed.contains(&x.number)
            }) {
                let grid_len = grid.len() - 1;
                grid[grid_len].push(light.number);
                passed.push(light.number);
                start_corner_number = light.number;
            } else {
                panic!("How?")
            }
            let mut row = vec![];
            grid.push(row);
            loop {
                let grid_len = grid.len();
                for entry in grid[grid_len - 2].clone() {
                    if let Some(light) = lights
                        .iter()
                        .find(|x| x.connected_with.contains(&entry) && !passed.contains(&x.number))
                    {
                        grid[grid_len - 1].push(light.number);
                        passed.push(light.number);
                    }
                }
                if (lights
                    .iter()
                    .filter(|x| !passed.contains(&x.number))
                    .collect::<Vec<&Light>>()
                    .is_empty())
                {
                    break;
                }
                let mut row = vec![];
                grid.push(row);
            }

            let mut coord1 = (0, 0);
            let mut coord1_provided = (47, 30);
            let mut coord2 = (0, 0);
            let mut coord2_provided = (29, 59);
            let mut coord3 = (0, 0);
            let mut coord3_provided = (56, 35);
            for (c, a) in grid.iter().enumerate() {
                for (n, b) in a.iter().enumerate() {
                    match b {
                        1 => coord1 = (c, n),
                        2 => coord2 = (c, n),
                        3 => coord3 = (c, n),
                        2026 => found_coord = (c, n),
                        _ => {}
                    }
                    if (coord1 != (0, 0)
                        && coord2 != (0, 0)
                        && coord3 != (0, 0)
                        && found_coord != (0, 0))
                    {
                        break;
                    }
                }
            }
            let mut finished = false;
            if ((coord1_provided.0 as i64 - coord2_provided.0 as i64).abs()
                == (coord1.0 as i64 - coord2.0 as i64).abs())
            {
                for c in 0..4 {
                    let mut rotated_90: Vec<Vec<i64>> = vec![vec![0; grid.len()]; grid.len()];
                    for i in 0..grid.len() {
                        for j in 0..grid.len() {
                            let new_pos = grid.len() - i - 1;
                            rotated_90[j][new_pos] = grid[i][j];
                            match rotated_90[j][grid.len() - i - 1] {
                                1 => coord1 = (j, new_pos),
                                2 => coord2 = (j, new_pos),
                                3 => coord3 = (j, new_pos),
                                2026 => found_coord = (j, new_pos),
                                _ => {}
                            }
                        }
                    }
                    for i in 0..grid.len() {
                        for j in 0..grid.len() {
                            grid[i][j] = rotated_90[i][j];
                        }
                    }
                    let shift_distance_x: i64 = coord1_provided.0 as i64 - coord1.0 as i64;
                    let shift_distance_y: i64 = coord1_provided.1 as i64 - coord1.1 as i64;

                    if ((
                        coord2.0 as i64 + shift_distance_x,
                        coord2.1 as i64 + shift_distance_y,
                    ) == coord2_provided
                        && (
                            coord3.0 as i64 + shift_distance_x,
                            coord3.1 as i64 + shift_distance_y,
                        ) == coord3_provided)
                    {
                        found_coord = (
                            found_coord.0 + shift_distance_x as usize,
                            found_coord.1 + shift_distance_y as usize,
                        );
                        finished = true;
                        break;
                    }
                }
            }
            if (finished) {
                break;
            }
        }
        // found_coord
        println!("{:?}", found_coord);
        0
    } else {
        panic!("Invalid part {}", part)
    }
}

fn light_connection_generator(lights: &mut Vec<Light>, line: &str) {
    let re = regex!(r"([0-9]*)*");

    let matches: Vec<i64> = re
        .find_iter(line)
        .filter_map(|digits| digits.as_str().parse().ok())
        .collect();

    let start_num = matches[0];
    let mut exists = false;
    for light in &*lights {
        if (light.number == start_num) {
            exists = true;
        }
    }

    if (!exists) {
        lights.push(Light {
            number: start_num,
            connections: 0,
            connected_with: Vec::new(),
        });
    }
    for connection in matches.iter().skip(1) {
        let find_existing_light = lights.iter_mut().find(|x| x.number == *connection);
        if let Some(light) = find_existing_light {
            if (light.number == *connection) {
                if (!light.connected_with.contains(&start_num)) {
                    light.connections += 1;
                    light.connected_with.push(start_num);
                }
            }
        } else {
            lights.push(Light {
                number: *connection,
                connections: 1,
                connected_with: vec![start_num],
            });
        }
        let base_light = lights.iter_mut().find(|x| x.number == start_num).unwrap();
        base_light.connections += 1;
        base_light.connected_with.push(*connection);
    }
}
