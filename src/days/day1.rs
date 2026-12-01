use std::collections::HashMap;

const INPUT: &str = include_str!("../../input/day1.txt");

pub fn solve() {
    part1();
    part2();
}

fn part1() {
    let mut id_map: HashMap<u32, usize> = HashMap::new();
    let numbers: Vec<u32> = INPUT
        .lines()
        .map(|number| number.parse::<u32>().unwrap())
        .collect();

    for n in numbers {
        *id_map.entry(n).or_default() += 1;
    }

    let mut containers: Vec<(u32, usize)> = id_map.into_iter().collect();

    containers.sort_by(|(_, a), (_, b)| b.cmp(a));

    let mut result = 1;
    for (id, _) in containers.iter().take(3) {
        result *= id;
    }

    println!("Day 1 Part 1: {}", result);
}

fn part2() {
    let mut id_map: HashMap<u32, usize> = HashMap::new();
    let numbers: Vec<u32> = INPUT
        .lines()
        .map(|number| number.parse::<u32>().unwrap())
        .collect();

    for n in numbers {
        *id_map.entry(n).or_default() += 1;
    }

    let mut containers: Vec<(u32, usize)> = id_map.into_iter().collect();

    containers.sort_by(|(_, a), (_, b)| a.cmp(b));

    let mut result = 1;
    for (id, _) in containers.iter().take(3) {
        result *= id;
    }

    println!("Day 1 Part 2: {}", result)
}
