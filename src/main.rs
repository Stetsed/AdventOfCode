#![allow(dead_code, unused, clippy::collapsible_if)]
#![feature(int_roundings)]
pub mod aoc_2026;
pub mod helper;
use std::{fs::File, io::Read, process::exit};

use crate::aoc_2026::*;
use crate::helper::graph::*;
fn main() {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day10") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    //     let input = "Seed: abcde
    // Password start: 60
    // Password length: 8";
    //     let input = "###################
    // #@#...#@....#@....#
    // #.#.#.#.###.#.#####
    // #...#.#.#.#.#.#...#
    // #.#####.#.#.#.#.#.#
    // #....S#...#S#...#S#
    // ###################";
    println!("{:?}", day10::run(1, &input));
}
