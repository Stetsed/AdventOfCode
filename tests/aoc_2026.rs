use advent_of_code::{aoc_2026::*, helper::structs::Coordinate};

#[test]
fn part1_day1_2026_t() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    let result = day1::run(1, input);
    assert_eq!(result, 186276);
}

#[test]
fn part2_day1_2026_t() {
    let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    let result = day1::run(2, input);
    assert_eq!(result, 193050);
}

#[test]
fn part1_day2_2026_t() {
    let input1 = "roygbv";
    let input2 = "vbgyor";
    let input3 = "vvvvvv";

    let result1 = day2::run(1, input1);
    let result2 = day2::run(1, input2);
    let result3 = day2::run(1, input3);
    assert_eq!(result1, 11);
    assert_eq!(result2, 30);
    assert_eq!(result3, 35);
}

#[test]
fn part2_day2_2026_t() {
    let input1 = "vrvbvg";
    let input2 = "groovyyoyo";
    let input3 = "roygbvroygbvroygbv";

    let result1 = day2::run(2, input1);
    let result2 = day2::run(2, input2);
    let result3 = day2::run(2, input3);
    assert_eq!(result1, 33);
    assert_eq!(result2, 55);
    assert_eq!(result3, 103);
}

#[test]
fn part1_day3_2026_t() {
    let input1 = "#...#
                        .....
                        .....
                        .....
                        #...#";
    let input2 = "#...#
                        .....
                        ..#.#
                        .....
                        #.#.#";
    let input3 = "#.#.#
                        .....
                        #.#.#
                        .....
                        #.#.#";

    let result1 = day3::run(1, &input1.replace("  ", ""));
    let result2 = day3::run(1, &input2.replace("  ", ""));
    let result3 = day3::run(1, &input3.replace("  ", ""));
    assert_eq!(result1, 1);
    assert_eq!(result2, 2);
    assert_eq!(result3, 5);
}

#[test]
fn part2_day3_2026_t() {
    let input1 = "#...#
                        .....
                        .....
                        .....
                        #...#";
    let input2 = "#..#..#
                        .......
                        .......
                        #..#..#
                        .......
                        .......
                        #..#..#";
    let input3 = "#######
                        #######
                        #######
                        #######
                        #######
                        #######
                        #######";

    let result1 = day3::run(2, &input1.replace("  ", ""));
    let result2 = day3::run(2, &input2.replace("  ", ""));
    let result3 = day3::run(2, &input3.replace("  ", ""));
    assert_eq!(result1, 1);
    assert_eq!(result2, 6);
    assert_eq!(result3, 196);
}

#[test]
fn part1_day4_2026_t() {
    let input1 = "rgbrgbrgbr";
    let input2 = "?rv";
    let input3 = "o??v???y";
    let input4 = "??bg?v??";
    let input5 = "??b?????";
    let input6 = "???";

    let result1 = day4::run(1, input1);
    let result2 = day4::run(1, input2);
    let result3 = day4::run(1, input3);
    let result4 = day4::run(1, input4);
    let result5 = day4::run(1, input5);
    let result6 = day4::run(1, input6);
    assert_eq!(result1, 3);
    assert_eq!(result2, 2);
    assert_eq!(result3, 5);
    assert_eq!(result4, 4);
    assert_eq!(result5, 1);
    assert_eq!(result6, 1);
}

#[test]
fn part2_day4_2026_t() {
    let input1 = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    let result1 = day4::run(2, input1);
    assert_eq!(result1, 16);
}

#[test]
fn part1_day5_2026_t() {
    let input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    let result1 = day5::run(1, input1);
    assert_eq!(result1, 4268);
}

#[test]
fn part2_day5_2026_t() {
    let input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    let result1 = day5::run(2, input1);
    assert_eq!(result1, 35332647);
}

#[test]
fn part1_day6_2026_t() {
    let input1 = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    let result1 = day6::run(1, input1);
    assert_eq!(result1, 6);
}

// There is no example given for part 2 that fits in our input format
// #[test]
// fn part2_day6_2026_t() {
//     let input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";
//
//     let result1 = day6::run(2, input1);
//     assert_eq!(result1, 35332647);
// }

#[test]
fn part1_day7_2026_t() {
    let input1 = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    let result1 = day7::run(1, input1);
    // Our result is the addition of the two coordinates
    assert_eq!(result1, Coordinate { x: 10185, y: 13797 });
}

// There is no example given for part 2 that can be resolved
// #[test]
// fn part2_day7_2026_t() {
//     let input1 = "A is at 10606,13707
// B is +17,-161 from A
// C is -91,+60 from D
// E is at 10379,13888
// G is +0,-0 from H
// SHOVEL is between F and C
// F is at 9960,13817
// D is between E and B";
//     let result1 = day7::run(2, input1);
//     // Our result is the addition of the two coordinates
//     assert_eq!(result1, Coordinate { x: 10185, y: 13797 });
// }

#[test]
fn part1_day8_2026_t() {
    let input1 = "Seed: abcde
Password start: 60
Password length: 8";

    let result1 = day8::run(1, input1);
    assert_eq!(result1, "dceacbed");
}

#[test]
fn part2_day8_2026_t() {
    let input1 = "Seed: abcde
Password start: 60
Password length: 8";

    let result1 = day8::run(2, input1);
    assert_eq!(result1, "edebcaac");
}

#[test]
fn part1_day9_2026_t() {
    let input1 = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    let result1 = day9::run(1, input1);
    assert_eq!(result1, 1853455);
}

#[test]
fn part1_day10_2026_t() {
    let input1 = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    let result1 = day10::run(1, input1);
    assert_eq!(result1, 48384);
}

#[test]
fn part2_day10_2026_t() {
    let input1 = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    let result1 = day10::run(2, input1);
    assert_eq!(result1, 11424);
}
