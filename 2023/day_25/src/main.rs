#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

pub fn main() {
    let data = include_str!("input.txt");
    // I have a feeling this number might not _always_ be 1492 but it works for my input
    println!("Part 1: {}", part_one::<1492>(data));
}

fn part_one<const N: usize>(data: &str) -> usize {
    let mut w = Weights::<N>::new(data);
    let vertex_size = w.find_min_cut();
    vertex_size * (N - vertex_size)
}

#[derive(Clone, Debug)]
struct Weights<const N: usize> {
    data: [[u8; N]; N],
    removed: [bool; N],
    size: [usize; N],
}

impl<const N: usize> Weights<N> {
    fn new(input: &str) -> Self {
        let mut vertices = input
            .lines()
            .map(|l| l.split_once(':').unwrap().0)
            .collect::<Vec<_>>();
        let mut data = [[0; N]; N];

        for (root_idx, connected_vertecies) in input
            .lines()
            .map(|l| l.split_once(": ").unwrap().1)
            .enumerate()
        {
            for v in connected_vertecies.split_whitespace() {
                if let Some(connected_idx) = vertices.iter().position(|&source| source == v) {
                    data[root_idx][connected_idx] = 1;
                    data[connected_idx][root_idx] = 1;
                } else {
                    let idx = vertices.len();
                    vertices.push(v);
                    data[root_idx][idx] = 1;
                    data[idx][root_idx] = 1;
                }
            }
        }
        Self {
            data,
            removed: [false; N],
            size: [1; N],
        }
    }

    fn find_min_cut(&mut self) -> usize {
        let (mut last, mut penultimate, mut weight) = self.find_last_cut();
        while weight > 3 {
            self.merge_vertices(last, penultimate);
            (last, penultimate, weight) = self.find_last_cut();
        }
        self.size[last]
    }

    fn merge_vertices(&mut self, source: usize, target: usize) {
        for v in 0..N {
            if v == target || v == source || self.removed[v] {
                continue;
            }
            let weight = self.data[target][v] + self.data[source][v];
            // Only need to update target vertex weight
            self.data[target][v] = weight;
            self.data[v][target] = weight;
        }

        // Mark source as removed
        self.removed[source] = true;

        // Update the size of affected vertices
        self.size[target] += self.size[source];
        self.size[source] = 0;
    }

    fn find_last_cut(&self) -> (usize, usize, u8) {
        // All currently active vertices except the root.
        let mut remaining: Vec<usize> = (1..N).filter(|&v| !self.removed[v]).collect();

        // Connection weights into the current set A,
        // which initially contains only vertex 0.
        let mut weights = self.data[0];

        let mut previous = 0;

        loop {
            // Select the vertex most strongly connected to A.
            let pos = remaining
                .iter()
                .enumerate()
                .max_by_key(|&(_, &v)| weights[v])
                .unwrap()
                .0;

            let v = remaining.swap_remove(pos);

            // Final vertex of this phase.
            if remaining.is_empty() {
                return (v, previous, weights[v]);
            }

            // Add v to A by updating the connection weights
            // of all remaining vertices.
            for &u in &remaining {
                weights[u] += self.data[v][u];
            }

            previous = v;
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn one() {
        let data = include_str!("test.txt");
        assert_eq!(54, part_one::<15>(data));
    }

    // No part 2 on day 25!
}
