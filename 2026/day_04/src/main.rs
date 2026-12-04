#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(dead_code)]

pub fn main() {
    let data = include_str!("input.txt");
    println!("Part 1: {}", part_one(data));
    println!("Part 2: {}", part_two(data));
}

fn part_one(data: &str) -> usize {
    data.lines()
        .map(str::as_bytes)
        .map(find_shortest_cycle)
        .sum()
}

fn part_two(data: &str) -> usize {
    let mega_barcode = data
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect::<Vec<_>>();
    find_shortest_cycle(&mega_barcode)
}

fn find_shortest_cycle(data: &[u8]) -> usize {
    for modulo in 1.. {
        if is_cycle(data, modulo) {
            return modulo;
        }
    }
    unreachable!()
}

fn is_cycle(data: &[u8], modulo: usize) -> bool {
    for start in 0..modulo {
        let mut colour = None;

        for &byte in data.iter().skip(start).step_by(modulo) {
            match byte {
                b'r' | b'o' | b'y' | b'g' | b'b' | b'v' => {
                    if colour.is_some_and(|c| c != byte) {
                        return false;
                    }
                    colour = Some(byte);
                }
                b'?' => {}
                _ => unreachable!(),
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn one() {
        let data = include_str!("test_1.txt");
        assert_eq!(16, part_one(data));
    }

    #[test]
    fn two() {
        let data = include_str!("test_2.txt");
        assert_eq!(16, part_two(data));
    }
}
