use bevy::picking::hover::HoverMap;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx};
use bevy::window::PrimaryWindow;

use crate::{
    GameEntity, GameState,
    config::{AnimalKind, TowerStats},
    economy::Bank,
    enemy::Fruit,
    map::{PATH_WIDTH, Path, in_play_area},
    projectile::Projectile,
    upgrades::{compute_stats, next_upgrade, sell_value},
    view::MainCamera,
};

pub const TOWER_SIZE: f32 = 46.0;

#[derive(Component)]
pub struct Tower {
    pub kind: AnimalKind,
    /// Upgrade tier per path.
    pub tiers: [u8; 3],
    /// Total money spent (used for the sell value).
    pub spent: u32,
    pub cooldown: Timer,
}

/// Animal currently being placed.
#[derive(Resource, Default)]
pub struct Placing(pub Option<AnimalKind>);

/// Clicked tower whose upgrades are shown in the sidebar.
#[derive(Resource, Default)]
pub struct SelectedTower(pub Option<Entity>);

#[derive(Resource)]
pub struct AnimalSprites(pub HashMap<AnimalKind, Handle<Image>>);

impl AnimalSprites {
    pub fn get(&self, kind: AnimalKind) -> Handle<Image> {
        self.0[&kind].clone()
    }
}

#[derive(Component)]
struct PlacementPreview;

#[derive(Component)]
struct RangeIndicator;

pub struct TowerPlugin;

impl Plugin for TowerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Placing>()
            .init_resource::<SelectedTower>()
            .init_resource::<AnimalSprites>()
            .add_systems(Startup, spawn_indicators)
            .add_systems(
                OnEnter(GameState::Playing),
                |mut placing: ResMut<Placing>, mut selected: ResMut<SelectedTower>| {
                    placing.0 = None;
                    selected.0 = None;
                },
            )
            .add_systems(
                Update,
                (select_with_keys, world_click, shoot).run_if(in_state(GameState::Playing)),
            )
            .add_systems(Update, update_indicators);
    }
}

impl FromWorld for AnimalSprites {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let map = AnimalKind::ALL
            .iter()
            .map(|k| (*k, assets.load(k.info().sprite)))
            .collect();
        AnimalSprites(map)
    }
}

fn spawn_indicators(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        RangeIndicator,
        Mesh2d(meshes.add(Circle::new(1.0))),
        MeshMaterial2d(materials.add(Color::srgba(1.0, 1.0, 1.0, 0.15))),
        Transform::from_xyz(0.0, 0.0, 1.5),
        Visibility::Hidden,
    ));
    commands.spawn((
        PlacementPreview,
        Sprite {
            custom_size: Some(Vec2::splat(TOWER_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 5.0),
        Visibility::Hidden,
    ));
}

pub fn cursor_world_pos(window: &Window, camera: (&Camera, &GlobalTransform)) -> Option<Vec2> {
    let (cam, cam_tf) = camera;
    window
        .cursor_position()
        .and_then(|c| cam.viewport_to_world_2d(cam_tf, c).ok())
}

/// Is the cursor over a UI element?
fn pointer_over_ui(hover: &HoverMap, nodes: &Query<(), With<Node>>) -> bool {
    hover
        .values()
        .flat_map(|hits| hits.keys())
        .any(|e| nodes.contains(*e))
}

fn can_place(pos: Vec2, path: &Path, towers: &Query<&Transform, With<Tower>>) -> bool {
    in_play_area(pos)
        && path.distance_to(pos) >= (PATH_WIDTH + TOWER_SIZE) / 2.0
        && towers
            .iter()
            .all(|t| t.translation.truncate().distance(pos) >= TOWER_SIZE)
}

pub fn select_with_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut placing: ResMut<Placing>,
    mut selected: ResMut<SelectedTower>,
    mut sfx: MessageWriter<PlaySfx>,
) {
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
            placing.0 = Some(kind);
            selected.0 = None;
            sfx.write(PlaySfx(Sfx::Select));
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        placing.0 = None;
        selected.0 = None;
    }
}

fn world_click(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    hover: Res<HoverMap>,
    ui_nodes: Query<(), With<Node>>,
    sprites: Res<AnimalSprites>,
    path: Res<Path>,
    mut placing: ResMut<Placing>,
    mut selected: ResMut<SelectedTower>,
    mut bank: ResMut<Bank>,
    towers: Query<&Transform, With<Tower>>,
    tower_entities: Query<(Entity, &Transform), With<Tower>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    if mouse.just_pressed(MouseButton::Right) {
        placing.0 = None;
        selected.0 = None;
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) || pointer_over_ui(&hover, &ui_nodes) {
        return;
    }
    let Some(pos) = cursor_world_pos(&window, *camera) else {
        return;
    };

    if let Some(kind) = placing.0 {
        let cost = kind.info().cost;
        if can_place(pos, &path, &towers) && bank.money >= cost {
            bank.money -= cost;
            let tower = spawn_tower(&mut commands, &sprites, kind, pos);
            placing.0 = None;
            selected.0 = Some(tower);
            sfx.write(PlaySfx(Sfx::Place));
        } else {
            sfx.write(PlaySfx(Sfx::Denied));
        }
        return;
    }

    selected.0 = tower_entities
        .iter()
        .find(|(_, t)| t.translation.truncate().distance(pos) < TOWER_SIZE / 2.0)
        .map(|(e, _)| e);
    if selected.0.is_some() {
        sfx.write(PlaySfx(Sfx::Select));
    }
}

fn spawn_tower(
    commands: &mut Commands,
    sprites: &AnimalSprites,
    kind: AnimalKind,
    pos: Vec2,
) -> Entity {
    let stats = compute_stats(kind, [0; 3]);
    commands
        .spawn((
            GameEntity,
            Tower {
                kind,
                tiers: [0; 3],
                spent: kind.info().cost,
                cooldown: Timer::from_seconds(stats.cooldown, TimerMode::Once),
            },
            stats,
            Sprite {
                image: sprites.get(kind),
                custom_size: Some(Vec2::splat(TOWER_SIZE)),
                ..default()
            },
            Transform::from_translation(pos.extend(2.0)),
        ))
        .id()
}

/// Buys the next tier of a path. Returns `true` on success.
pub fn buy_upgrade(
    tower: &mut Tower,
    stats: &mut TowerStats,
    bank: &mut Bank,
    path: usize,
) -> bool {
    let Some(upgrade) = next_upgrade(tower.kind, tower.tiers, path) else {
        return false;
    };
    if bank.money < upgrade.cost {
        return false;
    }
    bank.money -= upgrade.cost;
    tower.spent += upgrade.cost;
    tower.tiers[path] += 1;
    *stats = compute_stats(tower.kind, tower.tiers);
    true
}

pub fn sell_tower(commands: &mut Commands, entity: Entity, tower: &Tower, bank: &mut Bank) {
    bank.money += sell_value(tower.spent);
    commands.entity(entity).despawn();
}

fn update_indicators(
    state: Res<State<GameState>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    placing: Res<Placing>,
    selected: Res<SelectedTower>,
    sprites: Res<AnimalSprites>,
    path: Res<Path>,
    bank: Res<Bank>,
    towers: Query<&Transform, With<Tower>>,
    tower_stats: Query<(&Transform, &TowerStats), With<Tower>>,
    mut preview: Single<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (
            With<PlacementPreview>,
            Without<Tower>,
            Without<RangeIndicator>,
        ),
    >,
    mut range: Single<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            With<RangeIndicator>,
            Without<Tower>,
            Without<PlacementPreview>,
        ),
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let playing = *state.get() == GameState::Playing;
    let cursor = cursor_world_pos(&window, *camera);
    let (p_sprite, p_tf, p_vis) = &mut *preview;
    let (r_tf, r_vis, r_mat) = &mut *range;

    let placing_at = placing.0.filter(|_| playing).zip(cursor);
    if let Some((kind, pos)) = placing_at {
        let ok = can_place(pos, &path, &towers) && bank.money >= kind.info().cost;
        p_sprite.image = sprites.get(kind);
        p_sprite.color = if ok {
            Color::srgba(1.0, 1.0, 1.0, 0.8)
        } else {
            Color::srgba(1.0, 0.3, 0.3, 0.6)
        };
        p_tf.translation = pos.extend(5.0);
        **p_vis = Visibility::Visible;

        r_tf.translation = pos.extend(1.5);
        r_tf.scale = Vec3::splat(kind.info().base.range);
        **r_vis = Visibility::Visible;
        if let Some(mut mat) = materials.get_mut(&r_mat.0) {
            mat.color = if ok {
                Color::srgba(1.0, 1.0, 1.0, 0.15)
            } else {
                Color::srgba(1.0, 0.2, 0.2, 0.2)
            };
        }
        return;
    }

    **p_vis = Visibility::Hidden;
    match selected.0.and_then(|e| tower_stats.get(e).ok()) {
        Some((tf, stats)) => {
            r_tf.translation = tf.translation.truncate().extend(1.5);
            r_tf.scale = Vec3::splat(stats.range);
            **r_vis = Visibility::Visible;
            if let Some(mut mat) = materials.get_mut(&r_mat.0) {
                mat.color = Color::srgba(1.0, 1.0, 1.0, 0.15);
            }
        }
        None => **r_vis = Visibility::Hidden,
    }
}

fn shoot(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut towers: Query<(&mut Tower, &TowerStats, &Transform)>,
    fruits: Query<(Entity, &Fruit, &Transform)>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    for (mut tower, stats, tf) in &mut towers {
        tower.cooldown.tick(time.delta());
        if !tower.cooldown.is_finished() {
            continue;
        }
        let pos = tf.translation.truncate();
        // Targets: the fruits in range that are furthest along.
        let mut targets: Vec<_> = fruits
            .iter()
            .filter(|(_, _, t)| t.translation.truncate().distance(pos) <= stats.range)
            .map(|(e, f, _)| (e, f.progress))
            .collect();
        if targets.is_empty() {
            continue;
        }
        targets.sort_by(|a, b| b.1.total_cmp(&a.1));
        tower.cooldown = Timer::from_seconds(stats.cooldown, TimerMode::Once);
        sfx.write(PlaySfx(Sfx::Shoot(tower.kind)));

        let color = projectile_color(tower.kind);
        for i in 0..stats.multishot as usize {
            let target = targets[i % targets.len()].0;
            commands.spawn((
                GameEntity,
                Projectile::new(target, stats),
                Mesh2d(meshes.add(Circle::new(5.0))),
                MeshMaterial2d(materials.add(color)),
                Transform::from_translation(pos.extend(3.0)),
            ));
        }
    }
}

pub fn projectile_color(kind: AnimalKind) -> Color {
    match kind {
        AnimalKind::Monkey => Color::srgb(0.45, 0.3, 0.15),
        AnimalKind::Hippo => Color::srgb(0.6, 0.4, 0.6),
        AnimalKind::Giraffe => Color::srgb(0.95, 0.75, 0.3),
        AnimalKind::Elephant => Color::srgb(0.3, 0.6, 1.0),
        AnimalKind::Snake => Color::srgb(0.4, 0.9, 0.2),
        AnimalKind::Parrot => Color::srgb(1.0, 0.2, 0.3),
    }
}
