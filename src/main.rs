#![allow(dead_code, unused, clippy::collapsible_if)]
#![feature(int_roundings)]
mod aoc_2026;
use std::{fs::File, io::Read, process::exit};

pub use crate::aoc_2026::*;
fn main() {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day7") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }

    //     let mut input = "A is at 10606,13707
    // B is +17,-161 from A
    // C is -91,+60 from D
    // E is at 10379,13888
    // G is +0,-0 from H
    // SHOVEL is between F and C
    // F is at 9960,13817
    // D is between E and B";
    println!("{}", day7::run(1, &input));
}
