#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_panics_doc)]

pub fn main() {
    let data = include_str!("input.txt");
    // Count incidence of each id
    let mut counts = [0_u32; 1000];
    for id in data.lines().map(|l| l.parse::<usize>().unwrap()) {
        counts[id] += 1;
    }
    println!("Part 1: {}", part_one(&counts));
    println!("Part 2: {}", part_two(&counts));
}

fn part_one(counts: &[u32]) -> usize {
    // Find top 3 most frequent ids
    let mut max_1_id = 0;
    let mut max_1_count = 0;
    let mut max_2_id = 0;
    let mut max_2_count = 0;
    let mut max_3_id = 0;
    let mut max_3_count = 0;
    for (id, &count) in counts.iter().enumerate() {
        if count <= max_3_count {
            continue;
        }
        if count <= max_2_count {
            max_3_id = id;
            max_3_count = count;
            continue;
        }
        if count <= max_1_count {
            max_3_id = max_2_id;
            max_3_count = max_2_count;
            max_2_id = id;
            max_2_count = count;
            continue;
        }
        if count > max_1_count {
            max_3_id = max_2_id;
            max_3_count = max_2_count;
            max_2_id = max_1_id;
            max_2_count = max_1_count;
            max_1_id = id;
            max_1_count = count;
            continue;
        }
        unreachable!()
    }
    max_1_id * max_2_id * max_3_id
}

fn part_two(counts: &[u32]) -> usize {
    // Find top 3 least frequent ids
    let mut min_1_id = 0;
    let mut min_1_count = u32::MAX;
    let mut min_2_id = 0;
    let mut min_2_count = u32::MAX;
    let mut min_3_id = 0;
    let mut min_3_count = u32::MAX;
    for (id, &count) in counts.iter().enumerate().filter(|&(_, &v)| v > 0) {
        if count >= min_3_count {
            continue;
        }
        if count >= min_2_count {
            min_3_id = id;
            min_3_count = count;
            continue;
        }
        if count >= min_1_count {
            min_3_id = min_2_id;
            min_3_count = min_2_count;
            min_2_id = id;
            min_2_count = count;
            continue;
        }
        if count < min_1_count {
            min_3_id = min_2_id;
            min_3_count = min_2_count;
            min_2_id = min_1_id;
            min_2_count = min_1_count;
            min_1_id = id;
            min_1_count = count;
            continue;
        }
        unreachable!()
    }
    min_1_id * min_2_id * min_3_id
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn one() {
        let data = include_str!("test.txt");
        // Count incidence of each id
        let mut counts = [0_u32; 1000];
        for id in data.lines().map(|l| l.parse::<usize>().unwrap()) {
            counts[id] += 1;
        }
        assert_eq!(186_276, part_one(&counts));
    }

    #[test]
    fn two() {
        let data = include_str!("test.txt");
        // Count incidence of each id
        let mut counts = [0_u32; 1000];
        for id in data.lines().map(|l| l.parse::<usize>().unwrap()) {
            counts[id] += 1;
        }
        assert_eq!(193_050, part_two(&counts));
    }
}
