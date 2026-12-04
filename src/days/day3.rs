const INPUT: &str = include_str!("../../input/day3.txt");

pub fn solve() {
    let mut trees: Vec<(isize, isize)> = Vec::new();

    for (row, line) in INPUT.lines().enumerate() {
        for (col, value) in line.chars().enumerate() {
            if value == '#' {
                trees.push((row as isize, col as isize));
            }
        }
    }

    let mut squares_part1 = 0;
    let mut squares_part2 = 0;

    let length = trees.len();

    for i in 0..length {
        for j in (i + 1)..length {
            for k in (j + 1)..length {
                for l in (k + 1)..length {
                    let d1 = distance(trees[i], trees[j]);
                    let d2 = distance(trees[j], trees[l]);
                    let d3 = distance(trees[l], trees[k]);
                    let d4 = distance(trees[k], trees[i]);

                    let diagonal1 = distance(trees[i], trees[l]);
                    let diagonal2 = distance(trees[j], trees[k]);

                    if d1 == d2 && d1 == d3 && d1 == d4 && diagonal1 == diagonal2 {
                        let (row1, col1) = trees[i];
                        let (row2, col2) = trees[j];

                        // Quick way to assess if square is rotated or not
                        if row1 == row2 || col1 == col2 {
                            squares_part1 += 1;
                        }

                        squares_part2 += 1;
                    }
                }
            }
        }
    }

    println!("Day 3 Part 1: {}", squares_part1);
    println!("Day 3 Part 2: {}", squares_part2);
}

fn distance(a: (isize, isize), b: (isize, isize)) -> isize {
    let (row1, col1) = a;
    let (row2, col2) = b;

    let dx = col1 - col2;
    let dy = row1 - row2;

    dx * dx + dy * dy
}
