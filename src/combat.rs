use crate::bestiary::Bestiary;
use crate::creature::Creature;
use crate::dice::{Dice, Die};
use crate::stat_block::{DamageType, Effect};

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
        damage_type: DamageType,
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

pub fn resolve_attack(
    bestiary: &Bestiary,
    actor: &Creature,
    target: &Creature,
) -> Option<AttackEvent> {
    let actor_stat_block = bestiary.get(&actor.stat_block_id);
    let target_stat_block = bestiary.get(&target.stat_block_id);

    if let Effect::Attack(atk) = &actor_stat_block.actions[0].effect {
        let roll = Dice::new(1, Die::D20, atk.to_hit as i32).roll();

        let result = if roll.total >= target_stat_block.ac as i32 {
            let amount = atk.damage.roll().total.max(0) as u16;
            AttackResult::Hit {
                damage: amount,
                damage_type: atk.damage_type,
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

pub fn apply(event: &AttackEvent, creatures: &mut [Creature]) {
    if let AttackResult::Hit { damage, .. } = event.result
        && let Some(creature) = creatures.iter_mut().find(|c| c.id == event.target)
    {
        creature.take_damage(damage);
    }
}
