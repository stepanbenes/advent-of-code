use std::{cmp::Ordering, collections::HashMap};

use solver::SolverBase;

pub struct Solver {
    input: &'static str,
}

impl Solver {
    pub fn new(input: &'static str) -> Self {
        Solver { input }
    }

    fn solve_part(&self, mut comparer: impl FnMut(usize, usize) -> Ordering) -> String {
        let mut number_counts: HashMap<u32, usize> = HashMap::new();
        for line in self.input.lines() {
            let n: u32 = line.parse().unwrap();
            *number_counts.entry(n).or_default() += 1;
        }

        let mut pairs: Vec<(u32, usize)> = number_counts.into_iter().collect();

        pairs.sort_by(|a, b| comparer(a.1, b.1));

        let product: u32 = pairs.iter().take(3).map(|(n, _)| n).product();
        product.to_string()
    }
}

impl SolverBase for Solver {
    fn solve_part_one(&self) -> String {
        Solver::solve_part(&self, |a, b| b.cmp(&a))
    }

    fn solve_part_two(&self) -> String {
        Solver::solve_part(&self, |a, b| a.cmp(&b))
    }

    fn day_number(&self) -> usize {
        1
    }

    fn description(&self) -> &'static str {
        "Dusty Shed"
    }
}

#[cfg(test)]
mod part1_tests {
    use super::*;

    #[test]
    fn test_1() {
        let result = Solver::new(
            r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        )
        .solve_part_one();
        assert_eq!(result, "186276");
    }
}

#[cfg(test)]
mod part2_tests {
    use super::*;

    #[test]
    fn test_1() {
        let result = Solver::new(
            r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        )
        .solve_part_two();
        assert_eq!(result, "193050");
    }
}
