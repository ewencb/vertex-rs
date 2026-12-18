use rand::RngExt;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub enum Die {
    D4,
    D6,
    D8,
    D10,
    D12,
    D20,
    D100,
}
impl Die {
    pub fn sides(&self) -> u32 {
        match self {
            Die::D4 => 4,
            Die::D6 => 6,
            Die::D8 => 8,
            Die::D10 => 10,
            Die::D12 => 12,
            Die::D20 => 20,
            Die::D100 => 100,
        }
    }
}

/// Owns its faces, so a result can outlive the `Dice` that produced it.
pub struct RollResult {
    pub faces: Vec<u32>,
    pub total: i32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Dice {
    pub count: u32,
    pub die: Die,
    pub modifier: i32,
}
impl Dice {
    pub fn new(count: u32, die: Die, modifier: i32) -> Self {
        Dice {
            count,
            die,
            modifier,
        }
    }

    /// Borrows `self`, so the same dice can be rolled again.
    pub fn roll(&self) -> RollResult {
        let mut rng = rand::rng();
        let faces: Vec<u32> = (0..self.count)
            .map(|_| rng.random_range(1..=self.die.sides()))
            .collect();
        // `iter()` only borrows `faces`, so it can still be moved into the result.
        let sum: u32 = faces.iter().sum();
        RollResult {
            total: sum as i32 + self.modifier,
            faces,
        }
    }
}
