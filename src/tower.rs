use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::{
    GameState,
    config::AnimalKind,
    economy::Bank,
    enemy::Fruit,
    map::{PATH_WIDTH, Path},
    projectile::Projectile,
};

const TOWER_SIZE: f32 = 36.0;

#[derive(Component)]
pub struct Tower {
    pub kind: AnimalKind,
    pub cooldown: Timer,
}

/// Aktuell im Shop ausgewähltes Tier.
#[derive(Resource)]
pub struct Selected(pub AnimalKind);

pub struct TowerPlugin;

impl Plugin for TowerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Selected(AnimalKind::Monkey))
            .add_systems(
                Update,
                (select_with_keys, place_tower, shoot).run_if(in_state(GameState::Playing)),
            );
    }
}

fn select_with_keys(keys: Res<ButtonInput<KeyCode>>, mut selected: ResMut<Selected>) {
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
    ];
    for (key, kind) in digits.iter().zip(AnimalKind::ALL) {
        if keys.just_pressed(*key) {
            selected.0 = kind;
        }
    }
}

#[allow(clippy::too_many_arguments)] // Bevy-Systeme haben oft viele Parameter
fn place_tower(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    selected: Res<Selected>,
    path: Res<Path>,
    mut bank: ResMut<Bank>,
    towers: Query<&Transform, With<Tower>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let (cam, cam_tf) = *camera;
    let Some(pos) = window
        .cursor_position()
        .and_then(|c| cam.viewport_to_world_2d(cam_tf, c).ok())
    else {
        return;
    };
    let stats = selected.0.stats();
    let blocked = path.distance_to(pos) < (PATH_WIDTH + TOWER_SIZE) / 2.0
        || towers
            .iter()
            .any(|t| t.translation.truncate().distance(pos) < TOWER_SIZE);
    if blocked || bank.money < stats.cost {
        return;
    }
    bank.money -= stats.cost;
    commands
        .spawn((
            Tower {
                kind: selected.0,
                cooldown: Timer::from_seconds(stats.cooldown, TimerMode::Once),
            },
            Sprite::from_color(stats.color, Vec2::splat(TOWER_SIZE)),
            Transform::from_translation(pos.extend(2.0)),
        ))
        .with_child((
            Text2d::new(&stats.name[..1]),
            TextFont::from_font_size(20.0),
            TextColor(Color::BLACK),
            Transform::from_xyz(0.0, 0.0, 0.1),
        ));
}

fn shoot(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut towers: Query<(&mut Tower, &Transform)>,
    fruits: Query<(Entity, &Fruit, &Transform)>,
) {
    for (mut tower, tf) in &mut towers {
        tower.cooldown.tick(time.delta());
        if !tower.cooldown.is_finished() {
            continue;
        }
        let stats = tower.kind.stats();
        let pos = tf.translation.truncate();
        // Ziel: die Frucht in Reichweite, die am weitesten gekommen ist.
        let target = fruits
            .iter()
            .filter(|(_, _, t)| t.translation.truncate().distance(pos) <= stats.range)
            .max_by(|a, b| a.1.progress.total_cmp(&b.1.progress));
        if let Some((target, _, _)) = target {
            tower.cooldown.reset();
            commands.spawn((
                Projectile {
                    target,
                    damage: stats.damage,
                    speed: stats.projectile_speed,
                    splash: stats.splash,
                    slow: stats.slow,
                },
                Mesh2d(meshes.add(Circle::new(4.0))),
                MeshMaterial2d(materials.add(stats.color)),
                Transform::from_translation(pos.extend(3.0)),
            ));
        }
    }
}
