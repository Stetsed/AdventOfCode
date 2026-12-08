use std::str::Chars;

pub fn run(part: i64, input: &str) -> String {
    let mut input_lines = input.lines();
    let mut seed = input_lines
        .next()
        .unwrap()
        .split(": ")
        .nth(1)
        .unwrap()
        .to_string();
    let start = input_lines
        .next()
        .unwrap()
        .split(": ")
        .nth(1)
        .unwrap()
        .parse::<i64>()
        .unwrap();
    let length = input_lines
        .next()
        .unwrap()
        .split(": ")
        .nth(1)
        .unwrap()
        .parse::<i64>()
        .unwrap();
    println!("{} {} {}", seed, start, length);
    if (part == 1) {
        let mut previous_string = seed.clone();
        let mut current_string = String::new();
        let mut n = 1;
        let mut b = 0;
        while (current_string.len() < ((length + start) as usize)) {
            current_string = previous_string.clone();
            let ok: String = previous_string.chars().skip(b).take(n).collect();
            current_string.push_str(&ok.chars().rev().collect::<String>());
            previous_string = current_string.clone();
            // current_string += ;
            n += 1;
            b += 1;
        }
        current_string[(start - 1) as usize..(start + length - 1) as usize].to_string()
    } else if (part == 2) {
        let start = start + 100000000000000;
        let mut previous_string = seed.clone();
        let mut current_string = String::new();
        let mut n = 1;
        let mut b = 0;
        while (current_string.len() < ((length + start) as usize)) {
            current_string = previous_string.clone();
            let ok: String = previous_string.chars().skip(b).take(n).collect();
            current_string.push_str(&ok.chars().rev().collect::<String>());
            previous_string = current_string.clone();
            // current_string += ;
            n += 1;
            b += 1;
        }
        current_string[(start - 1) as usize..(start + length - 1) as usize].to_string()
    } else {
        panic!("Invalid part provided for day 8 {}", part);
    }
}
