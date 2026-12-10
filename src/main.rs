#![allow(dead_code, unused, clippy::collapsible_if)]
#![feature(int_roundings)]
pub mod aoc_2026;
pub mod helper;
use std::{fs::File, io::Read, process::exit};

use crate::helper::graph::*;
fn main() {
    let mut graph = Graph::new();
    let node1 = Node::new("1", Some(&["2", "5"]));
    let node2 = Node::new("2", Some(&["1", "3", "4"]));
    let node3 = Node::new("3", Some(&["2", "4"]));
    let node4 = Node::new("4", Some(&["1", "2", "3", "6"]));
    let node5 = Node::new("5", Some(&["1", "6"]));
    let node6 = Node::new("6", Some(&["4", "5"]));
    graph.add_node(node1);
    graph.add_node(node2);
    graph.add_node(node3);
    graph.add_node(node4);
    graph.add_node(node5);
    graph.add_node(node6);

    let result2 = graph.bfs("2", "6").unwrap();

    println!("Bruh {:?}", result2);
    // let mut input: String = String::new();
    // if let Ok(mut file) = File::open("./inputs/day10") {
    //     file.read_to_string(&mut input).unwrap();
    // } else {
    //     exit(0);
    // }
    // //     let input = "Seed: abcde
    // // Password start: 60
    // // Password length: 8";
    // //     let input = "###################
    // // #@#...#@....#@....#
    // // #.#.#.#.###.#.#####
    // // #...#.#.#.#.#.#...#
    // // #.#####.#.#.#.#.#.#
    // // #....S#...#S#...#S#
    // // ###################
    // //
    // // #########################
    // // #@..#.#@....#@..#.#@....#
    // // #.###.#.#####.#.#.#####.#
    // // #.....#.#...#.#.#.#.#...#
    // // #####.#.#.###.###.#.#.###
    // // #....S#....S#....S#....S#
    // // #########################
    // //
    // // #########################
    // // #@..#...#@....#.#@......#
    // // #.#.#.#.#.#####.#.#.#####
    // // #.#...#.#.#.....#.#.....#
    // // #.#######.#.###.#.#####.#
    // // #...#...#.#...#.#.#...#.#
    // // #.#.#.###.###.#.#.###.#.#
    // // #.#....S#.....#S#...#..S#
    // // #########################
    // // ";
    // println!("{:?}", day10::run(1, &input));
}
