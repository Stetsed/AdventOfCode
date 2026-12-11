use itertools::Itertools;

pub fn run(part: i64, input: &str) -> i64 {
    if part == 1 {
        part_1(input)
    } else if part == 2 {
        part_2(input);
        0
    } else {
        panic!("Invalid part provided for day 11 {}", part);
    }
}

fn part_2(input: &str) -> i64 {
    // A = New Value, B = Old Value, C/D = Constants
    // A = C - B -> B = A - C
    // A = B + C -> B = A - C
    // A = C - B if B <> D
    // A = B + C if B <> D = B = A - C if B <> D
    // A = C - B if B <> D = B = A - C if B <>D
    //
    // B = A - C if B < D else B = A
    //
    //FIXME: This method doesn't seem like it will work because of it's recursive dependance on
    //resolving B sadly, new method needed
    let mut acceptable_ids: Vec<i64> = vec![2026];
    for (index, line) in input.lines().rev().enumerate() {
        let temporary_id_store = acceptable_ids.clone();
        acceptable_ids.clear();
        let terms: Vec<&str> = line.split(" ").collect();

        for term_a in &temporary_id_store {
            let term_c = if (terms[3] == "-") {
                terms[2].parse::<i64>().unwrap()
            } else {
                terms[4].parse::<i64>().unwrap()
            };
            if (terms.len() == 5) {
                acceptable_ids.push(term_a - term_c);
            } else {
                let term_d = terms[8].parse::<i64>().unwrap();
                // B = A - C if B < D else B = A
                if (terms[7] == "<") {
                    if (*term_a - term_c < term_d) {
                        println!("Pushed less than combined");
                        acceptable_ids.push(*term_a - term_c);
                    }
                    if (*term_a < term_d) {
                        println!("Pushed less than term a");
                        acceptable_ids.push(*term_a);
                    }
                }
                // B = A - C if B > D else B = A
                else {
                    if (*term_a - term_c > term_d) {
                        println!("Pushed greater than combined");
                        acceptable_ids.push(*term_a - term_c);
                    }
                    if (*term_a > term_d) {
                        println!("Pushed greater than term a");
                        acceptable_ids.push(*term_a - term_c);
                    }
                }
            }
        }
        println!("{}", line);

        println!("New {:?}", acceptable_ids);
        println!("Old {:?}", temporary_id_store);
        if (index == 4) {
            break;
        }
    }
    0
}

fn part_1(input: &str) -> i64 {
    let mut acc = 2026;
    for line in input.lines() {
        let terms: Vec<&str> = line.split(" ").collect();

        if (terms.len() == 5) {
            let term_a = terms[2].parse::<i64>().unwrap_or(acc);
            let term_b = terms[4].parse::<i64>().unwrap_or(acc);
            if (terms[3] == "-") {
                acc = term_a - term_b;
            } else {
                acc = term_a + term_b;
            }
        } else if (terms.len() == 9) {
            let term_a = terms[2].parse::<i64>().unwrap_or(acc);
            let term_b = terms[4].parse::<i64>().unwrap_or(acc);
            let term_c = acc;
            let term_d = terms[8].parse::<i64>().unwrap();

            if (terms[7] == ">") {
                if (!(term_c > term_d)) {
                    continue;
                }
            } else {
                if (!(term_c < term_d)) {
                    continue;
                }
            }
            if (terms[3] == "-") {
                acc = term_a - term_b;
            } else {
                acc = term_a + term_b;
            }
        }
    }
    return acc;
}
