use advent_of_code::aoc_2026::*;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::process::exit;
use std::{fs::File, io::Read};

fn part1_day1_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day2_2025";
    if let Ok(mut file) = File::open("./inputs/day1") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day1::run(black_box(1), &input)));
}

fn part2_day1_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day1_2025";
    if let Ok(mut file) = File::open("./inputs/day1") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day1::run(black_box(2), &input)));
}
criterion_group!(day1_2026, part1_day1_2026, part2_day1_2026);

fn part1_day2_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day2_2025";
    if let Ok(mut file) = File::open("./inputs/day2") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day2::run(black_box(1), &input)));
}

fn part2_day2_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day2_2025";
    if let Ok(mut file) = File::open("./inputs/day2") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day2::run(black_box(2), &input)));
}

criterion_group!(day2_2026, part1_day2_2026, part2_day2_2026);

fn part1_day3_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day3_2025";
    if let Ok(mut file) = File::open("./inputs/day3") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day3::run(black_box(1), &input)));
}

fn part2_day3_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day3_2025";
    if let Ok(mut file) = File::open("./inputs/day3") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day3::run(black_box(2), &input)));
}

criterion_group!(day3_2026, part1_day3_2026, part2_day3_2026);

fn part1_day4_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day4_2025";
    if let Ok(mut file) = File::open("./inputs/day4") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day4::run(black_box(1), &input)));
}

fn part2_day4_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day4_2025";
    if let Ok(mut file) = File::open("./inputs/day4") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day4::run(black_box(2), &input)));
}

criterion_group!(day4_2026, part1_day4_2026, part2_day4_2026);

fn part1_day5_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day5_2025";
    if let Ok(mut file) = File::open("./inputs/day5") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day5::run(black_box(1), &input)));
}

fn part2_day5_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day5_2025";
    if let Ok(mut file) = File::open("./inputs/day5") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day5::run(black_box(2), &input)));
}

criterion_group!(day5_2026, part1_day5_2026, part2_day5_2026);

fn part1_day6_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day6_2026";
    if let Ok(mut file) = File::open("./inputs/day6") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day6::run(black_box(1), &input)));
}

fn part2_day6_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day6_2026";
    if let Ok(mut file) = File::open("./inputs/day6") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day6::run(black_box(2), &input)));
}

criterion_group!(day6_2026, part1_day6_2026, part2_day6_2026);

fn part1_day7_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day7_2026";
    if let Ok(mut file) = File::open("./inputs/day7") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day7::run(black_box(1), &input)));
}

fn part2_day7_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day7_2026";
    if let Ok(mut file) = File::open("./inputs/day7") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day7::run(black_box(2), &input)));
}

criterion_group!(day7_2026, part1_day7_2026, part2_day7_2026);

fn part1_day8_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day8_2026";
    if let Ok(mut file) = File::open("./inputs/day8") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day8::run(black_box(1), &input)));
}

fn part2_day8_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day8_2026";
    if let Ok(mut file) = File::open("./inputs/day8") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day8::run(black_box(2), &input)));
}

criterion_group!(day8_2026, part1_day8_2026, part2_day8_2026);

fn part1_day9_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day9_2026";
    if let Ok(mut file) = File::open("./inputs/day9") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day9::run(black_box(1), &input)));
}

fn part2_day9_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day9_2026";
    if let Ok(mut file) = File::open("./inputs/day9") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day9::run(black_box(2), &input)));
}

criterion_group!(day9_2026, part1_day9_2026, part2_day9_2026);

fn part1_day10_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part1_day10_2026";
    if let Ok(mut file) = File::open("./inputs/day10") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day10::run(black_box(1), &input)));
}

fn part2_day10_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    let id = "part2_day10_2026";
    if let Ok(mut file) = File::open("./inputs/day10") {
        file.read_to_string(&mut input).unwrap();
    } else {
        println!("Not running {} due to lack of input file", id);
        return;
    }
    b.bench_function(id, |a| a.iter(|| day10::run(black_box(2), &input)));
}

criterion_group!(day10_2026, part1_day10_2026, part2_day10_2026);

criterion_main!(
    day1_2026, day2_2026, day3_2026, day4_2026, day5_2026, day6_2026, day7_2026, day8_2026,
    day9_2026, day10_2026
);
