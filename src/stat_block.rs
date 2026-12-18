use crate::dice::Dice;
use serde::Deserialize;

pub fn load_stat_block(filename: &str) -> StatBlock {
    let text = std::fs::read_to_string(filename).expect("no file");
    // `StatBlock` owns its data, so it can outlive the local `text` it was parsed from.
    ron::from_str(&text).expect("bad data")
}

#[derive(Debug, Deserialize, Clone)]
pub struct StatBlock {
    pub id: String,
    pub name: String,
    pub ac: u8,
    pub hp: u16,
    pub initiative: i8,
    pub actions: Vec<Feature>,
}
#[derive(Debug, Deserialize, Clone)]
pub struct Feature {
    pub name: String,
    pub usage: Usage,
    pub effect: Effect,
    pub text: String,
}

#[derive(Debug, Deserialize, Clone)]
pub enum Usage {
    AtWill,
    PerDay(u8),
    Recharge(u8),
    RechargeAfterRest,
}

#[derive(Debug, Deserialize, Clone)]
pub enum Effect {
    Text,
    Attack(Attack),
}

#[derive(Debug, Deserialize, Clone)]
pub struct Attack {
    pub to_hit: i8,
    pub reach: u8,
    pub damage: Dice,
    pub damage_type: DamageType,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq)]
pub enum DamageType {
    Acid,
    Bludgeoning,
    Cold,
    Fire,
    Force,
    Lightning,
    Necrotic,
    Piercing,
    Poison,
    Psychic,
    Radiant,
    Slashing,
    Thunder,
}
