#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

pub fn main() {
    let data = include_str!("input.txt");
    println!("Part 1: {}", part_one(data));
    println!("Part 2: {}", part_two(data));
}

fn part_one(data: &str) -> u32 {
    rainbow_distance(data.bytes())
}

fn part_two(data: &str) -> u32 {
    let mut chars = data.bytes().collect::<Vec<_>>();
    chars.sort_unstable_by_key(|&a| sorted_rainbow_position(a));
    rainbow_distance(chars.into_iter())
}

const fn rainbow_position(char: u8) -> u32 {
    match char {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => 6,
    }
}

const fn sorted_rainbow_position(char: u8) -> u32 {
    match char {
        b'r' => 0,
        b'v' => 1,
        b'b' => 2,
        b'g' => 3,
        b'y' => 4,
        b'o' => 5,
        _ => 6,
    }
}

fn rainbow_distance(chars: impl Iterator<Item = u8>) -> u32 {
    let mut current = 0;
    chars
        .filter(|&b| b > 64 && b < 124)
        .map(rainbow_position)
        .fold(0, |acc, x| {
            let same_rot = x > current;
            let diff = if same_rot {
                x - current
            } else {
                6 + x - current
            };
            current = x;
            acc + diff
        })
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn one() {
        assert_eq!(11, part_one("roygbv"));
        assert_eq!(30, part_one("vbgyor"));
        assert_eq!(35, part_one("vvvvvv"));
    }

    #[test]
    fn two() {
        assert_eq!(32, part_two("rybryb"));
        assert_eq!(33, part_two("vrvbvg"));
        assert_eq!(55, part_two("groovyyoyo"));
        assert_eq!(103, part_two("roygbvroygbvroygbv"));
    }
}
