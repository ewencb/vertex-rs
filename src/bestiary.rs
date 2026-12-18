use crate::stat_block::{StatBlock, load_stat_block};
use std::collections::HashMap;

#[derive(Default)]
pub struct Bestiary {
    pub blocks: HashMap<String, StatBlock>,
}
impl Bestiary {
    pub fn new() -> Self {
        Bestiary::default()
    }

    pub fn add(&mut self, filename: &str) {
        let sb = load_stat_block(filename);
        // The key is cloned because `sb` itself is moved in as the value.
        self.blocks.insert(sb.id.clone(), sb);
    }

    pub fn get(&self, id: &str) -> &StatBlock {
        &self.blocks[id]
    }
}
