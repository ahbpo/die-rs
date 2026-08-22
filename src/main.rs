use rand::{self, RngExt};
use regex::Regex;

fn main() {}

struct Die {
    level: u32,
    modifier: u32,
}

impl Die {
    fn new(level: u32, modifier: u32) -> Die {
        Die { level, modifier }
    }

    fn from_notation(notation: &str) -> Result<Die, ()> {
        let re = Regex::new(r"^([0-9]*)d([0-9]+)$").unwrap();
        if !re.is_match(notation) {
            Err(())?
        }

        let caps = re.captures(notation).unwrap();
        let mut level: u32 = 1;
        let mut modifier: u32 = 1;

        match caps.len() {
            1 => {
                level = caps.get(1).unwrap().as_str().parse().unwrap();
                modifier = 1;
            }
            2 => {
                level = caps.get(2).unwrap().as_str().parse().unwrap();
                modifier = caps.get(1).unwrap().as_str().parse().unwrap();
            }
            _ => Err(())?,
        }
        Ok(Die::new(level, modifier))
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
