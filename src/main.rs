#![allow(dead_code, unused, clippy::collapsible_if)]
#![feature(int_roundings)]
pub mod aoc_2026;
pub mod helper;
use std::{fs::File, io::Read, process::exit};

use crate::aoc_2026::*;
use crate::helper::graph::*;
fn main() {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day11") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    //     let input = "Seed: abcde
    // Password start: 60
    // Password length: 8";
    let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    println!("{:?}", day11::run(2, &input));
}
