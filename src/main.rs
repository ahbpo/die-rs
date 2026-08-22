use rand::{self, RngExt};

fn main() {}

struct Die {
    level: u32,
    modifier: u32,
}

impl Die {
    fn new(level: u32, modifier: u32) -> Die {
        Die { level, modifier }
    }

    fn roll(&self) -> Vec<u32> {
        let mut rng = rand::rng();
        let mut result = vec![];
        for _ in 1..=self.modifier {
            result.push(rng.random_range(1..=self.level));
        }
        result
    }

    fn roll_one(&self) -> u32 {
        let mut rng = rand::rng();
        rng.random_range(1..=self.level)
    }
}
