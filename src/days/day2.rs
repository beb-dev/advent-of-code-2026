use std::collections::HashMap;

const INPUT: &str = include_str!("../../input/day2.txt");

pub fn solve() {
    part1();
    part2();
}

fn part1() {
    let mut cmds: Vec<char> = vec!['r'];

    let iter = INPUT.lines().flat_map(|line| line.chars()).map(|c| c);
    cmds.extend(iter);

    let mut distance_map: HashMap<(char, char), usize> = HashMap::new();

    let waypoints: Vec<char> = "roygbvroygbvroygbv".chars().collect();

    for i in 0..=6 {
        let start = i + 1;
        let end = i + 6;
        for j in start..=end {
            let wp1 = waypoints[i];
            let wp2 = waypoints[j];
            distance_map.insert((wp1, wp2), j - i);
            //println!("({}, {}) -> {}", c1, c2, j - i);
        }
    }

    let mut distance: usize = 0;

    for pair in cmds.windows(2) {
        distance += distance_map.get(&(pair[0], pair[1])).unwrap();
    }

    println!("Day 2 Part 1: {}", distance);
}

fn part2() {
    let mut cmds_counter: HashMap<char, usize> = HashMap::new();

    // Starting location
    *cmds_counter.entry('r').or_default() += 1;

    INPUT.lines().flat_map(|line| line.chars()).for_each(|c| {
        *cmds_counter.entry(c).or_default() += 1;
    });

    let mut cmds: Vec<char> = Vec::new();
    let pattern = "rvbgyo";

    for (_, c) in pattern.chars().enumerate() {
        if let Some(count) = cmds_counter.get(&c) {
            cmds.resize(cmds.len() + count, c);
        }
    }

    let mut distance_map: HashMap<(char, char), usize> = HashMap::new();

    let waypoints: Vec<char> = "roygbvroygbvroygbv".chars().collect();

    for i in 0..=6 {
        let start = i + 1;
        let end = i + 6;
        for j in start..=end {
            let wp1 = waypoints[i];
            let wp2 = waypoints[j];
            distance_map.insert((wp1, wp2), j - i);
            //println!("({}, {}) -> {}", c1, c2, j - i);
        }
    }

    let mut distance: usize = 0;

    for pair in cmds.windows(2) {
        distance += distance_map.get(&(pair[0], pair[1])).unwrap();
    }

    println!("Day 2 Part 2: {}", distance);
}
