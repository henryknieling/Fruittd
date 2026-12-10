use bevy::prelude::*;

use crate::{GameState, config::FruitKind, economy::Bank, map::Path};

#[derive(Component)]
pub struct Fruit {
    pub kind: FruitKind,
    pub hp: f32,
    /// Index des nächsten Wegpunkts.
    pub next: usize,
    /// Zurückgelegte Strecke (für Zielwahl „am weitesten vorne").
    pub progress: f32,
    pub slow: Option<(f32, Timer)>,
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_fruits.run_if(in_state(GameState::Playing)));
    }
}

pub fn spawn_fruit(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    kind: FruitKind,
    pos: Vec2,
    next: usize,
    progress: f32,
) {
    let s = kind.stats();
    commands.spawn((
        Fruit {
            kind,
            hp: s.hp,
            next,
            progress,
            slow: None,
        },
        Mesh2d(meshes.add(Circle::new(s.radius))),
        MeshMaterial2d(materials.add(s.color)),
        Transform::from_translation(pos.extend(1.0)),
    ));
}

fn move_fruits(
    mut commands: Commands,
    time: Res<Time>,
    path: Res<Path>,
    mut bank: ResMut<Bank>,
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
                bank.lives = bank.lives.saturating_sub(1);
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
