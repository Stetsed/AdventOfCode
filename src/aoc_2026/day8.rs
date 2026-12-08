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
    if (part == 1) {
        triangle_number_resolution(seed, start, length)
    } else if (part == 2) {
        triangle_number_resolution(seed, start + 100000000000000, length)
    } else {
        panic!("Invalid part provided for day 8 {}", part);
    }
}

fn triangle_number_resolution(seed: String, start: i64, length: i64) -> String {
    let seed_length = seed.len();
    let mut output = String::new();
    for mut current_index in ((start) - 1) as usize..((start + length) - 1) as usize {
        while (current_index >= seed_length) {
            let offset_index = (current_index - seed_length) as f64;
            let triangle_number_row =
                ((1_f64 + (1_f64 + 8_f64 * offset_index).sqrt()) / 2_f64).floor();
            let reduced_triangle_number =
                offset_index - triangle_number_row * (triangle_number_row - 1_f64) / 2_f64;
            current_index =
                (2_f64 * triangle_number_row - 2_f64 - reduced_triangle_number) as usize;
        }
        output.push(seed.chars().nth(current_index).unwrap());
    }
    output
}

fn naive_resolution(seed: String, start: i64, length: i64) -> String {
    let mut previous_string = seed.clone();
    let mut current_string = String::new();
    let mut n = 1;
    let mut b = 0;
    while (current_string.len() < ((length + start) as usize)) {
        current_string = previous_string.clone();
        let ok: String = previous_string.chars().skip(b).take(n).collect();
        current_string.push_str(&ok.chars().rev().collect::<String>());
        previous_string = current_string.clone();
        n += 1;
        b += 1;
    }
    current_string[(start - 1) as usize..(start + length - 1) as usize].to_string()
}
