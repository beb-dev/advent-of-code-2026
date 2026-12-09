use std::collections::HashMap;

const INPUT: &str = include_str!("../../input/day2.txt");

pub fn solve() {
    part1();
    part2();
}

fn part1() {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    let pattern_length = pattern.len();

    let char_to_index_map: HashMap<char, usize> = pattern
        .into_iter()
        .enumerate()
        .map(|(index, c)| (c, index))
        .collect();

    let mut distance = 0;
    let mut last_index = 0;

    INPUT.lines().flat_map(|line| line.chars()).for_each(|c| {
        let index = *char_to_index_map.get(&c).unwrap();

        if last_index < index {
            distance += index - last_index;
        } else {
            distance += pattern_length - last_index;
            distance += index;
        }

        last_index = index;
    });

    println!("Day 2 Part 1: {}", distance);
}

fn part2() {
    // Ordered by longest distance between waypoints
    let pattern = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut char_counter_map: HashMap<char, usize> = HashMap::new();

    // Starting point
    char_counter_map.insert('r', 1);

    INPUT.lines().flat_map(|line| line.chars()).for_each(|c| {
        *char_counter_map.entry(c).or_insert(0) += 1;
    });

    // Sums all distances traveled between two identical waypoints
    let mut distance = char_counter_map
        .values()
        .fold(0, |acc, x| acc + ((x - 1) * pattern.len()));

    // Sums all distances between unique waypoints
    let start = 0;
    let end = pattern.len() - 1;
    for i in start..end {
        let p1 = pattern[i];
        if char_counter_map.contains_key(&p1) {
            let mut next_distance = pattern.len();
            for j in i + 1..pattern.len() {
                let p2 = pattern[j];
                next_distance -= 1;

                if char_counter_map.contains_key(&p2) {
                    distance += next_distance;
                    break;
                }
            }
        }
    }

    println!("Day 2 Part 1: {}", distance);
}
