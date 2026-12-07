use crate::helper::structs::Coordinate;
use itertools::Itertools;
use regex::regex;
use std::{collections::HashMap, process::exit};
use z3::{
    Solver,
    ast::{Int, Real},
};
#[derive(Debug, Clone)]
struct Location {
    id: String,
    x: i64,
    y: i64,
    from: Option<(String, Coordinate)>,
    between: Option<[String; 2]>,
}

pub fn run(part: i64, input: &str) -> Coordinate {
    if (part == 1) {
        let mut locations: Vec<Location> = Vec::new();
        location_list_generator(&mut locations, input);
        resolve_location(&locations, "SHOVEL")
    } else if (part == 2) {
        part2_solver(input)
    } else {
        panic!("Invalid part provided for day 7 {}", part);
    }
}

fn part2_solver(input: &str) -> Coordinate {
    let id_of_self = regex!(r"([A-Z]*)\ ");
    let mut map: HashMap<String, (Real, Real)> = HashMap::new();
    let mut solver = Solver::new();
    for line in input.lines() {
        let id = id_of_self
            .captures(line)
            .unwrap()
            .get(0)
            .unwrap()
            .as_str()
            .trim();

        let node = get_or_create(&mut map, id);

        let split_line: Vec<&str> = line.split(" ").collect();
        if (split_line.len() == 4) {
            // A is at X,Y
            let mut split_x_y = split_line[3].split(",");
            solver += node.0.eq(Real::from_int(&Int::from_i64(
                split_x_y.next().unwrap().parse::<i64>().unwrap(),
            )));
            solver += node.1.eq(Real::from_int(&Int::from_i64(
                split_x_y.next().unwrap().parse::<i64>().unwrap(),
            )));
        } else if (split_line.len() == 5) {
            // A is X,Y from B
            let mut split_x_y = split_line[2].split(",");

            let node_b = get_or_create(&mut map, split_line[4]);

            solver += node.0.eq(node_b.0
                + Real::from_int(&Int::from_i64(
                    split_x_y.next().unwrap().parse::<i64>().unwrap(),
                )));
            solver += node.1.eq(node_b.1
                + Real::from_int(&Int::from_i64(
                    split_x_y.next().unwrap().parse::<i64>().unwrap(),
                )))
        } else if (split_line.len() == 6) {
            // A is between B and C
            let node_b = get_or_create(&mut map, split_line[3]);
            let node_c = get_or_create(&mut map, split_line[5]);

            solver += node
                .0
                .eq((node_b.0 + node_c.0) / Real::from_int(&Int::from_i64(2)));
            solver += node
                .1
                .eq((node_b.1 + node_c.1) / Real::from_int(&Int::from_i64(2)));
        } else {
            panic!("Invalid line!");
        }
    }
    assert!(solver.check() == z3::SatResult::Sat);
    let x = get_or_create(&mut map, "X").0;
    let y = get_or_create(&mut map, "X").1;
    let mut solutions = solver.solutions([x, y], false);
    if let Some(solution) = solutions.next() {
        if (solutions.count() > 0) {
            panic!("There are more than 1 solution, error in input data",)
        } else {
            Coordinate {
                x: solution[0].as_rational().unwrap().0,
                y: solution[1].as_rational().unwrap().0,
            }
        }
    } else {
        panic!("No solutions available!");
    }
}

fn get_or_create(map: &mut HashMap<String, (Real, Real)>, key: &str) -> (Real, Real) {
    if (map.contains_key(key)) {
        map[key].clone()
    } else {
        map.insert(
            key.to_string(),
            (
                Real::new_const((key.to_string() + "_x")),
                Real::new_const((key.to_string() + "_y")),
            ),
        );
        map[key].clone()
    }
}

fn location_list_generator(locations: &mut Vec<Location>, input: &str) {
    let id_of_self = regex!(r"([A-Z]*)\ ");
    let mut id = "INVALID";
    for line in input.lines() {
        id = id_of_self
            .captures(line)
            .unwrap()
            .get(0)
            .unwrap()
            .as_str()
            .trim();
        let mut new_location = Location {
            id: id.to_string(),
            x: i64::MAX,
            y: i64::MAX,
            from: None,
            between: None,
        };
        let split: Vec<&str> = line.split(" ").collect();
        if (split.len() == 4) {
            let mut split_coords = split[3].split(",");
            new_location.x = split_coords.next().unwrap().parse().unwrap();
            new_location.y = split_coords.next().unwrap().parse().unwrap();
        } else if (split.len() == 5) {
            let mut split_coords = split[2].split(",");
            let coord = Coordinate {
                x: split_coords.next().unwrap().parse().unwrap(),
                y: split_coords.next().unwrap().parse().unwrap(),
            };
            let from = split[4].to_string();
            new_location.from = Some((from, coord));
        } else if (split.len() == 6) {
            new_location.between = Some([split[3].to_string(), split[5].to_string()]);
        }
        locations.push(new_location);
    }
}

fn resolve_location(locations: &Vec<Location>, location_id: &str) -> Coordinate {
    if locations.iter().find(|x| x.id == location_id).unwrap().x != i64::MAX
        && locations.iter().find(|x| x.id == location_id).unwrap().y != i64::MAX
    {
        return Coordinate {
            x: locations.iter().find(|x| x.id == location_id).unwrap().x,
            y: locations.iter().find(|x| x.id == location_id).unwrap().y,
        };
    }
    if let Some(between) = &locations
        .iter()
        .find(|x| x.id == location_id)
        .unwrap()
        .between
    {
        let resolve_1 = resolve_location(locations, &between[0]);
        let resolve_2 = resolve_location(locations, &between[1]);

        return Coordinate {
            x: (resolve_1.x + resolve_2.x) / 2,
            y: (resolve_1.y + resolve_2.y) / 2,
        };
    }

    if let Some(from) = &locations.iter().find(|x| x.id == location_id).unwrap().from {
        let resolve_1 = resolve_location(&mut locations.clone(), &from.0);

        return Coordinate {
            x: (resolve_1.x + from.1.x),
            y: (resolve_1.y + from.1.y),
        };
    }

    Coordinate { x: 0, y: 0 }
}
