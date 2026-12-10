use bevy::prelude::*;

use crate::{
    GameState,
    economy::Bank,
    enemy::{Fruit, spawn_fruit},
};

#[derive(Component)]
pub struct Projectile {
    pub target: Entity,
    pub damage: f32,
    pub speed: f32,
    pub splash: f32,
    pub slow: Option<(f32, f32)>,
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
    mut projectiles: Query<(Entity, &Projectile, &mut Transform), Without<Fruit>>,
    mut fruits: Query<(Entity, &mut Fruit, &Transform)>,
) {
    for (e, p, mut tf) in &mut projectiles {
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
        commands.entity(e).despawn();
        for (fe, mut fruit, ftf) in &mut fruits {
            let hit = if p.splash > 0.0 {
                ftf.translation.truncate().distance(target) <= p.splash
            } else {
                fe == p.target
            };
            if hit {
                fruit.hp -= p.damage;
                if let Some((factor, secs)) = p.slow {
                    fruit.slow = Some((factor, Timer::from_seconds(secs, TimerMode::Once)));
                }
            }
        }
    }
}

fn kill_fruits(
    mut commands: Commands,
    mut bank: ResMut<Bank>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    fruits: Query<(Entity, &Fruit, &Transform)>,
) {
    for (e, fruit, tf) in &fruits {
        if fruit.hp > 0.0 {
            continue;
        }
        let s = fruit.kind.stats();
        bank.money += s.reward;
        commands.entity(e).despawn();
        if let Some((kind, count)) = s.splits_into {
            for i in 0..count {
                // Leicht versetzt, damit die Teile nicht exakt übereinander liegen.
                let back = i as f32 * 14.0;
                spawn_fruit(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    kind,
                    tf.translation.truncate(),
                    fruit.next,
                    fruit.progress - back,
                );
            }
        }
    }
}
