use std::collections::HashSet;

// const INPUT: &str = include_str!("../../input/day5.txt");
const INPUT: &str = include_str!("../../input/day5_test.txt");

#[derive(Debug)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    BKSP,
}

pub fn solve() {
    part1();
    part2();
}

fn part1() {
    // assert!(append(10, 1) == 101);
    // assert!(multiply(10, 2) == 20);
    // assert!(multiply(50, 2) == 100);
    // assert!(divide(10, 2) == 5);
    // assert!(divide(11, 2) == 5);
    // assert!(replace(101, 1, 8) == 808);
    // assert!(replace(101, 1, 1) == 101);
    // assert!(oct(123) == 173);
    // assert!(oct(173) == 255);
    // assert!(bksp(0) == 0);
    // assert!(bksp(3) == 0);
    // assert!(bksp(9) == 0);
    // assert!(bksp(26) == 2);
    // assert!(bksp(226) == 22);
    // assert!(bksp(2126) == 212);

    // let buttons = parse_buttons();
    // let mut numbers: HashSet<i64> = HashSet::with_capacity(1024); 


    // let sums: i64 = numbers.iter().sum();

    // println!("Day 5 Part 1: {}", sums);
}

fn part2() {
    println!("Day 5 Part 2:")
}

fn press_button(num: i32, button: Button) -> i32 {
    match button {
        Button::Append(a) => append(num, a),
        Button::Multiply(a) => multiply(num, a),
        Button::Divide(a) => divide(num, a),
        Button::Replace(from, to) => replace(num, from, to),
        Button::Octal => oct(num),
        Button::BKSP => bksp(num),
    }
}

fn append(num: i32, append_value: i32) -> i32 {
    if num == 0 {
        return append_value;
    }
    return multiply(num, 10) + append_value;
}

fn multiply(a: i32, b: i32) -> i32 {
    return a * b;
} 

fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Cannot divide by zero!");
    }
    return (a as f32 / b as f32).floor() as i32;
} 


fn replace(num: i32, from: i32, to: i32) -> i32 {
    if from == to {
        return num;
    }

    let mut n = num;
    let mut result = 0;
    let mut mult = 1;

    while n > 0 {
        let digit = n % 10;
        if digit == from {
            result += to * mult;
        }
        mult *= 10;
        n /= 10;
    }

    return result;
}

fn oct(num: i32) -> i32 {
    return format!("{:o}", num).parse().unwrap();
}

fn bksp(num: i32) -> i32 {
    return divide(num, 10);
}

fn parse_buttons() -> Vec<Button> {
    INPUT
        .split_whitespace()
        .map(|button|{
            let nums: Vec<i32> = button
                .chars()
                .filter(|c| c.is_digit(10))
                .map(|n| n.to_digit(10).unwrap() as i32)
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