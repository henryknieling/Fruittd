use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx};

use crate::{
    GameState,
    config::TowerStats,
    economy::Bank,
    enemy::{Fruit, spawn_fruit},
    fruit_art::FruitArt,
};

/// How far a piercing projectile searches for its next target.
const PIERCE_SEARCH: f32 = 150.0;

#[derive(Component)]
pub struct Projectile {
    pub target: Entity,
    pub damage: f32,
    pub speed: f32,
    pub splash: f32,
    pub slow: Option<(f32, f32)>,
    pub poison: Option<(f32, f32)>,
    pub big_bonus: f32,
    /// How many more fruits this projectile can hit.
    pub pierce_left: u32,
    pub hit: Vec<Entity>,
}

impl Projectile {
    pub fn new(target: Entity, s: &TowerStats) -> Self {
        Self {
            target,
            damage: s.damage,
            speed: s.projectile_speed,
            splash: s.splash,
            slow: s.slow,
            poison: s.poison,
            big_bonus: s.big_bonus,
            pierce_left: s.pierce,
            hit: Vec::new(),
        }
    }

    fn hit_fruit(&self, fruit: &mut Fruit) {
        let bonus = if fruit.kind.is_big() {
            1.0 + self.big_bonus
        } else {
            1.0
        };
        fruit.hp -= self.damage * bonus;
        if let Some((factor, secs)) = self.slow {
            fruit.apply_slow(factor, secs);
        }
        if let Some((dps, secs)) = self.poison {
            fruit.apply_poison(dps, secs);
        }
    }
}

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (move_projectiles, kill_fruits)
                .chain()
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn move_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut projectiles: Query<(Entity, &mut Projectile, &mut Transform), Without<Fruit>>,
    mut fruits: Query<(Entity, &mut Fruit, &Transform)>,
) {
    for (e, mut p, mut tf) in &mut projectiles {
        let Ok((_, _, target_tf)) = fruits.get(p.target) else {
            commands.entity(e).despawn();
            continue;
        };
        let target = target_tf.translation.truncate();
        let pos = tf.translation.truncate();
        let step = p.speed * time.delta_secs();
        if pos.distance(target) > step {
            tf.translation += ((target - pos).normalize() * step).extend(0.0);
            continue;
        }
        tf.translation = target.extend(3.0);

        for (fe, mut fruit, ftf) in &mut fruits {
            let hit = if p.splash > 0.0 {
                ftf.translation.truncate().distance(target) <= p.splash
            } else {
                fe == p.target
            };
            if hit {
                p.hit_fruit(&mut fruit);
            }
        }
        let current = p.target;
        p.hit.push(current);
        p.pierce_left = p.pierce_left.saturating_sub(1);

        // Pierce: continue to the nearest fruit not hit yet.
        let next = (p.pierce_left > 0)
            .then(|| {
                fruits
                    .iter()
                    .filter(|(fe, f, _)| !p.hit.contains(fe) && f.hp > 0.0)
                    .map(|(fe, _, t)| (fe, t.translation.truncate().distance(target)))
                    .filter(|(_, d)| *d <= PIERCE_SEARCH)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(fe, _)| fe)
            })
            .flatten();
        match next {
            Some(t) => p.target = t,
            None => commands.entity(e).despawn(),
        }
    }
}

fn kill_fruits(
    mut commands: Commands,
    mut bank: ResMut<Bank>,
    art: Res<FruitArt>,
    fruits: Query<(Entity, &Fruit, &Transform)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    for (e, fruit, tf) in &fruits {
        if fruit.hp > 0.0 {
            continue;
        }
        let s = fruit.kind.stats();
        bank.money += s.reward;
        commands.entity(e).despawn();
        sfx.write(PlaySfx(Sfx::Squish(fruit.kind)));
        if let Some((kind, count)) = s.splits_into {
            for i in 0..count {
                // Slightly staggered so the pieces don't overlap exactly.
                let back = i as f32 * 14.0;
                spawn_fruit(
                    &mut commands,
                    &art,
                    kind,
                    tf.translation.truncate(),
                    fruit.next,
                    fruit.progress - back,
                );
            }
        }
    }
}
