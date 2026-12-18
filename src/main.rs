use vertex_rs::bestiary::Bestiary;
use vertex_rs::combat::{AttackResult, apply, resolve_attack};
use vertex_rs::creature::Creature;

fn main() {
    let mut bestiary = Bestiary::new();
    bestiary.add("data/statblocks/goblin_minion.ron");

    let mut creatures = vec![
        Creature::new(1, "goblin_minion", &bestiary),
        Creature::new(2, "goblin_minion", &bestiary),
        Creature::new(3, "goblin_minion", &bestiary),
    ];
    let mut round = 1;
    while creatures[0].alive() && creatures[1].alive() {
        println!("--- Round {round} ---");
        if let Some(event) = resolve_attack(&bestiary, &creatures[0], &creatures[1]) {
            apply(&event, &mut creatures);
            let hp = creatures.iter().find(|c| c.id == event.target).unwrap().hp;
            match event.result {
                AttackResult::Hit {
                    damage,
                    damage_type,
                } => println!(
                    "#{} hits #{} for {damage} {damage_type:?} damage! ({} HP left)",
                    event.attacker, event.target, hp
                ),
                AttackResult::Miss => println!("#{} misses #{}!", event.attacker, event.target),
            }
        }
        if creatures[1].alive()
            && let Some(event) = resolve_attack(&bestiary, &creatures[1], &creatures[0])
        {
            apply(&event, &mut creatures);
            let hp = creatures.iter().find(|c| c.id == event.target).unwrap().hp;
            match event.result {
                AttackResult::Hit {
                    damage,
                    damage_type,
                } => println!(
                    "#{} hits #{} for {damage} {damage_type:?} damage! ({} HP left)",
                    event.attacker, event.target, hp
                ),
                AttackResult::Miss => println!("#{} misses #{}!", event.attacker, event.target),
            }
        }

        round += 1;
    }
}
