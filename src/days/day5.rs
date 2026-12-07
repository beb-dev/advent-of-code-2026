use std::collections::{HashSet, VecDeque};

const INPUT: &str = include_str!("../../input/day5.txt");

#[derive(Debug, Eq, Hash, PartialEq)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    BKSP,
}

pub fn solve() {
    part1();
    part2();
}

fn part1() {
    let buttons: Vec<Button> = parse_buttons();
    let mut numbers: HashSet<i64> = HashSet::with_capacity(1024);

    for button1 in buttons.iter() {
        let num1 = press(0, &button1);
        numbers.insert(num1);

        for button2 in buttons.iter() {
            let num2 = press(num1, &button2);
            numbers.insert(num2);

            for button3 in buttons.iter() {
                let num3 = press(num2, &button3);
                numbers.insert(num3);
            }
        }
    }

    let sums: i64 = numbers.iter().sum();

    println!("Day 5 Part 1: {}", sums);
}

fn part2() {
    let buttons: Vec<Button> = parse_buttons();
    let mut numbers: HashSet<i64> = HashSet::with_capacity(1024);
    let mut cache: HashSet<(i64, &Button)> = HashSet::with_capacity(2 ^ 20);
    let mut press_queue: VecDeque<(i64, &Button)> = VecDeque::with_capacity(2 ^ 20);

    for button in buttons.iter() {
        press_queue.push_back((0, &button));
    }

    while let Some((num, button)) = press_queue.pop_front() {
        if cache.contains(&(num, &button)) {
            continue;
        }

        let mut next_num = press(num, &button);

        if next_num > 9999 {
            next_num = num;
        }

        numbers.insert(next_num);
        cache.insert((num, &button));

        for next_button in buttons.iter() {
            press_queue.push_back((next_num, &next_button));
        }
    }

    let sums: i64 = numbers.iter().sum();

    println!("Day 5 Part 2: {}", sums);
}

fn press(num: i64, button: &Button) -> i64 {
    match button {
        Button::Append(a) => append(num, *a),
        Button::Multiply(a) => multiply(num, *a),
        Button::Divide(a) => divide(num, *a),
        Button::Replace(from, to) => replace(num, *from, *to),
        Button::Octal => oct(num),
        Button::BKSP => bksp(num),
    }
}

fn append(num: i64, append_value: i64) -> i64 {
    if num == 0 {
        return append_value;
    }
    return multiply(num, 10) + append_value;
}

fn multiply(a: i64, b: i64) -> i64 {
    return a * b;
}

fn divide(a: i64, b: i64) -> i64 {
    if b == 0 {
        panic!("Cannot divide by zero!");
    }
    return (a as f32 / b as f32).floor() as i64;
}

fn replace(num: i64, from: i64, to: i64) -> i64 {
    // Slow, should lookup how to replace without using string
    let old = num.to_string();
    let new = old.replace(&from.to_string(), &to.to_string());
    return new.parse::<i64>().unwrap();
}

fn oct(num: i64) -> i64 {
    // Slow, should lookup how to convert without using string
    return format!("{:o}", num).parse().unwrap();
}

fn bksp(num: i64) -> i64 {
    return divide(num, 10);
}

fn parse_buttons() -> Vec<Button> {
    INPUT
        .split_whitespace()
        .map(|button| {
            let nums: Vec<i64> = button
                .chars()
                .filter(|c| c.is_digit(10))
                .map(|n| n.to_digit(10).unwrap() as i64)
                .collect();

            match button {
                s if s.contains("*") => Button::Multiply(nums[0]),
                s if s.contains("/") => Button::Divide(nums[0]),
                s if s.contains("->") => Button::Replace(nums[0], nums[1]),
                s if s.contains("oct") => Button::Octal,
                s if s.contains("bksp") => Button::BKSP,
                _ => Button::Append(nums[0]),
            }
        })
        .collect()
}
