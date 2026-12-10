use bevy::prelude::*;

use crate::{
    GameEntity, GameState, config::FruitKind, economy::LifeLost, fruit_art::FruitArt, map::Path,
};

#[derive(Component)]
pub struct Fruit {
    pub kind: FruitKind,
    pub hp: f32,
    /// Index of the next waypoint.
    pub next: usize,
    /// Distance travelled (for "furthest along" targeting).
    pub progress: f32,
    pub slow: Option<(f32, Timer)>,
    /// Poison: (damage per second, remaining time).
    pub poison: Option<(f32, Timer)>,
}

impl Fruit {
    pub fn apply_slow(&mut self, factor: f32, secs: f32) {
        let stronger = self.slow.as_ref().is_none_or(|(f, _)| factor <= *f);
        if stronger {
            self.slow = Some((factor, Timer::from_seconds(secs, TimerMode::Once)));
        }
    }

    pub fn apply_poison(&mut self, dps: f32, secs: f32) {
        let stronger = self.poison.as_ref().is_none_or(|(d, _)| dps >= *d);
        if stronger {
            self.poison = Some((dps, Timer::from_seconds(secs, TimerMode::Once)));
        }
    }
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (move_fruits, tick_poison).run_if(in_state(GameState::Playing)),
        );
    }
}

pub fn spawn_fruit(
    commands: &mut Commands,
    art: &FruitArt,
    kind: FruitKind,
    pos: Vec2,
    next: usize,
    progress: f32,
) {
    let s = kind.stats();
    let fruit = commands
        .spawn((
            GameEntity,
            Fruit {
                kind,
                hp: s.hp,
                next,
                progress,
                slow: None,
                poison: None,
            },
            Transform::from_translation(pos.extend(1.0)),
            Visibility::default(),
        ))
        .id();
    art.attach(commands, fruit, kind);
}

fn move_fruits(
    mut commands: Commands,
    time: Res<Time>,
    path: Res<Path>,
    mut lost: MessageWriter<LifeLost>,
    mut q: Query<(Entity, &mut Fruit, &mut Transform)>,
) {
    for (e, mut fruit, mut tf) in &mut q {
        let mut factor = 1.0;
        if let Some((f, timer)) = &mut fruit.slow {
            factor = *f;
            if timer.tick(time.delta()).is_finished() {
                fruit.slow = None;
            }
        }
        let mut step = fruit.kind.stats().speed * factor * time.delta_secs();
        fruit.progress += step;
        while step > 0.0 {
            let Some(&target) = path.0.get(fruit.next) else {
                lost.write(LifeLost {
                    amount: fruit.kind.stats().damage,
                    pos: tf.translation.truncate(),
                });
                commands.entity(e).despawn();
                break;
            };
            let pos = tf.translation.truncate();
            let dist = pos.distance(target);
            if dist <= step {
                tf.translation = target.extend(1.0);
                step -= dist;
                fruit.next += 1;
            } else {
                tf.translation += ((target - pos).normalize() * step).extend(0.0);
                step = 0.0;
            }
        }
    }
}

fn tick_poison(time: Res<Time>, mut q: Query<&mut Fruit>) {
    for mut fruit in &mut q {
        let Some((dps, timer)) = &mut fruit.poison else {
            continue;
        };
        let dmg = *dps * time.delta_secs();
        let done = timer.tick(time.delta()).is_finished();
        fruit.hp -= dmg;
        if done {
            fruit.poison = None;
        }
    }
}
