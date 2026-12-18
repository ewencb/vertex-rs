use rand::RngExt;
use serde::Deserialize;
use std::collections::HashMap;

fn main() {
    let mut bestiary = Bestiary::new();
    bestiary.add("data/statblocks/goblin_minion.ron");

    let mut goblin1 = Creature::new(1, "goblin_minion", &bestiary);
    let mut goblin2 = Creature::new(2, "goblin_minion", &bestiary);

    let mut round = 1;
    while goblin1.alive() && goblin2.alive() {
        println!("--- Round {round} ---");
        // These borrows end when `attack` returns, so the goblins can swap `&` and `&mut` below.
        if let Some(event) = attack(&bestiary, &goblin1, &mut goblin2) {
            match event.result {
                AttackResult::Hit {
                    damage,
                    damage_type,
                    target_hp,
                    target_down,
                } => {
                    println!(
                        "#{} hits #{} for {damage} {damage_type} damage!",
                        event.attacker, event.target,
                    );
                    println!("#{} has {}HP left", event.target, target_hp);
                    if target_down {
                        println!("target down");
                        break;
                    }
                }
                AttackResult::Miss => println!("#{} misses!", event.attacker),
            }
        }
        if let Some(event) = attack(&bestiary, &goblin2, &mut goblin1) {
            match event.result {
                AttackResult::Hit {
                    damage,
                    damage_type,
                    target_hp,
                    target_down,
                } => {
                    println!(
                        "#{} hits #{} for {damage} {damage_type} damage!",
                        event.attacker, event.target,
                    );
                    println!("#{} has {}HP left", event.target, target_hp);
                    if target_down {
                        println!("target down");
                        break;
                    }
                }
                AttackResult::Miss => println!("#{} misses!", event.attacker),
            }
        }
        round += 1;
    }
}

/// Reads `bestiary` and `actor` through shared borrows; only `target` is borrowed mutably.
fn attack(bestiary: &Bestiary, actor: &Creature, target: &mut Creature) -> Option<AttackEvent> {
    let actor_stat_block = bestiary.get(&actor.stat_block_id);
    let target_stat_block = bestiary.get(&target.stat_block_id);

    if let Effect::Attack(atk) = &actor_stat_block.actions[0].effect {
        let roll = Dice::new(1, Die::D20, atk.to_hit as i32).roll();

        let result = if roll.total >= target_stat_block.ac as i32 {
            let amount = atk.damage.roll().total.max(0) as u16;
            target.take_damage(amount);
            AttackResult::Hit {
                damage: amount,
                damage_type: atk.damage_type.clone(),
                target_hp: target.hp,
                target_down: !target.alive(),
            }
        } else {
            AttackResult::Miss
        };

        Some(AttackEvent {
            attacker: actor.id,
            target: target.id,
            action: actor_stat_block.actions[0].name.clone(),
            roll: AttackRoll {
                faces: roll.faces,
                bonus: atk.to_hit,
                total: roll.total,
                target_ac: target_stat_block.ac,
            },
            result,
        })
    } else {
        None
    }
}

fn load_stat_block(filename: &str) -> StatBlock {
    let text = std::fs::read_to_string(filename).expect("no file");
    // `StatBlock` owns its data, so it can outlive the local `text` it was parsed from.
    ron::from_str(&text).expect("bad data")
}

/// Owns every stat block; everything else borrows from it or refers to blocks by id.
struct Bestiary {
    blocks: HashMap<String, StatBlock>,
}

#[derive(Debug, Clone)]
pub struct AttackRoll {
    pub faces: Vec<u32>,
    pub bonus: i8,
    pub total: i32,
    pub target_ac: u8,
}

#[derive(Debug, Clone)]
pub enum AttackResult {
    Hit {
        damage: u16,
        damage_type: String,
        target_hp: u16,
        target_down: bool,
    },
    Miss,
}

#[derive(Debug, Clone)]
pub struct AttackEvent {
    pub attacker: u32, // creature ids, not references
    pub target: u32,
    pub action: String,
    pub roll: AttackRoll,
    pub result: AttackResult,
}
impl Bestiary {
    fn new() -> Self {
        Bestiary {
            blocks: HashMap::new(),
        }
    }

    fn add(&mut self, filename: &str) {
        let sb = load_stat_block(filename);
        // The key is cloned because `sb` itself is moved in as the value.
        self.blocks.insert(sb.id.clone(), sb);
    }

    /// The returned reference is tied to `&self`, not `id`; panics if the id is unknown.
    fn get(&self, id: &str) -> &StatBlock {
        &self.blocks[id]
    }
}

#[derive(Debug, Deserialize, Clone)]
enum Die {
    D4,
    D6,
    D8,
    D10,
    D12,
    D20,
    D100,
}

impl Die {
    fn sides(&self) -> u32 {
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
struct RollResult {
    faces: Vec<u32>,
    total: i32,
}

#[derive(Debug, Deserialize, Clone)]
struct Dice {
    count: u32,
    die: Die,
    modifier: i32,
}

impl Dice {
    fn new(count: u32, die: Die, modifier: i32) -> Self {
        Dice {
            count,
            die,
            modifier,
        }
    }

    /// Borrows `self`, so the same dice can be rolled again.
    fn roll(&self) -> RollResult {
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

#[derive(Debug, Deserialize, Clone)]
struct StatBlock {
    id: String,
    name: String,
    ac: u8,
    hp: u16,
    initiative: i8,
    actions: Vec<Feature>,
}

#[derive(Debug, Deserialize, Clone)]
struct Feature {
    name: String,
    usage: Usage,
    effect: Effect,
    text: String,
}

#[derive(Debug, Deserialize, Clone)]
enum Usage {
    AtWill,
    PerDay(u8),
    Recharge(u8),
    RechargeAfterRest,
}
#[derive(Debug, Deserialize, Clone)]
enum Effect {
    Text,
    Attack(Attack),
}

#[derive(Debug, Deserialize, Clone)]
struct Attack {
    to_hit: i8,
    reach: u8,
    damage: Dice,
    // or an enum later
    damage_type: String,
}

/// Stores an owned id rather than a `&StatBlock`, avoiding a lifetime parameter on `Creature`.
struct Creature {
    id: u32,
    hp: u16,
    stat_block_id: String,
}

impl Creature {
    /// Borrows `bestiary` only for the call, the new creature keeps no reference to it.
    fn new(id: u32, stat_block_id: &str, bestiary: &Bestiary) -> Self {
        Creature {
            id,
            // `u16` is `Copy`, so this copies the value out of the borrowed stat block.
            hp: bestiary.get(stat_block_id).hp,
            stat_block_id: stat_block_id.to_string(),
        }
    }
    /// Builder style takes `self` by value and moves it back out, so no borrow is held.
    fn with_hp(mut self, hp: u16) -> Self {
        self.hp = hp;
        self
    }

    fn alive(&self) -> bool {
        self.hp > 0
    }

    /// Needs exclusive access to change `hp`, returns the remaining HP as a copy.
    fn take_damage(&mut self, amount: u16) -> u16 {
        self.hp = self.hp.saturating_sub(amount);
        self.hp
    }
}
