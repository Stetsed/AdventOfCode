use std::process::exit;

use regex::regex;
#[derive(Debug, Clone, Copy)]
struct Coordinate {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone)]
struct Location {
    id: String,
    x: i64,
    y: i64,
    from: Option<(String, Coordinate)>,
    between: Option<[String; 2]>,
}

pub fn run(part: i64, input: &str) -> i64 {
    let mut locations: Vec<Location> = Vec::new();
    location_list_generator(&mut locations, input);
    println!("{:#?}", locations);
    if (part == 1) {
        let end = resolve_location(&locations, "SHOVEL");
        return end.x + end.y;
    }
    0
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
    println!("{}", location_id);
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
