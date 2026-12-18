use crate::stat_block::{StatBlock, load_stat_block};
use std::collections::HashMap;

#[derive(Default)]
pub struct Bestiary {
    pub stat_blocks: HashMap<String, StatBlock>,
}
impl Bestiary {
    pub fn new() -> Self {
        Bestiary::default()
    }

    pub fn add(&mut self, stat_block_id: &str) {
        let stat_block = load_stat_block(stat_block_id);
        self.stat_blocks
            .insert(stat_block_id.to_string(), stat_block);
    }

    pub fn get(&self, stat_block_id: &str) -> &StatBlock {
        &self.stat_blocks[stat_block_id]
    }
}
