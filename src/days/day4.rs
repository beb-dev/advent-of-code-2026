const INPUT: &str = include_str!("../../input/day4.txt");

pub fn solve() {
    part1();
    part2();
}

fn part1() {
    let barcodes: Vec<Vec<char>> = INPUT
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut cost = 0;

    for barcode in barcodes {
        cost += get_cost(&barcode);
    }

    println!("Day 4 Part 1: {}", cost);
}

fn part2() {
    let barcode: Vec<char> = INPUT
        .lines()
        .flat_map(|line| line.chars())
        .collect();

    let cost = get_cost(&barcode);

    println!("Day 4 Part 2: {}", cost)
}

fn get_cost(barcode: &Vec<char>) -> usize {
    let mut cost = 1;

    while cost < barcode.len() {
        if match_pattern(barcode, cost) {
            break;
        }
        cost += 1;
    }

    return cost;
}

fn match_pattern(barcode: &Vec<char>, pattern_length: usize) -> bool {
    for i in 0..pattern_length {
        let mut c1 = barcode[i];
        let start = i + pattern_length;
        let end = barcode.len();

        for j in (start..end).step_by(pattern_length){
            let c2 = barcode[j];

            if c1 != '?' && c2 != '?' && c1 != c2  {
                return false;
            }

            if c1 == '?' {
                c1 = c2;
            }
        }
    }
    return true;
}