use crate::bestiary::Bestiary;

pub struct Creature {
    pub id: u32,
    pub hp: u16,
    pub stat_block_id: String,
}
impl Creature {
    pub fn new(id: u32, stat_block_id: &str, bestiary: &Bestiary) -> Self {
        Creature {
            id,
            hp: bestiary.get(stat_block_id).hp,
            stat_block_id: stat_block_id.to_string(),
        }
    }
    pub fn with_hp(mut self, hp: u16) -> Self {
        self.hp = hp;
        self
    }

    pub fn alive(&self) -> bool {
        self.hp > 0
    }

    pub fn take_damage(&mut self, amount: u16) -> u16 {
        self.hp = self.hp.saturating_sub(amount);
        self.hp
    }
}
