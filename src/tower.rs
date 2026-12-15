use bevy::ecs::system::SystemParam;
use bevy::picking::hover::HoverMap;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx};
use bevy::window::PrimaryWindow;

use crate::{
    GameEntity, GameState,
    config::{AnimalKind, TowerStats},
    economy::{Bank, Digestion, Pile, claim_pile},
    elephant::{self, Elephant, ElephantAssets},
    giraffe::{self, Giraffe, GiraffeAssets, HEAD_OFFSET, SWING_RANGE},
    hippo::{self, Hippo, HippoAssets},
    map::{PATH_WIDTH, Path, WaterAreas, in_play_area},
    monkey::{self, Monkey, MonkeyAssets},
    parrot::{self, Parrot, ParrotAssets},
    snake::{self, Snake, SnakeAssets},
    view::MainCamera,
};

pub const TOWER_SIZE: f32 = 46.0;

#[derive(Component)]
pub struct Tower {
    pub kind: AnimalKind,
}

/// Animal currently being placed.
#[derive(Resource, Default)]
pub struct Placing(pub Option<AnimalKind>);

/// Clicked tower whose stats are shown in the sidebar.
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
struct ModelPreview(AnimalKind);

#[derive(SystemParam)]
struct TowerModels<'w> {
    giraffe: Res<'w, GiraffeAssets>,
    hippo: Res<'w, HippoAssets>,
    elephant: Res<'w, ElephantAssets>,
    monkey: Res<'w, MonkeyAssets>,
    snake: Res<'w, SnakeAssets>,
    parrot: Res<'w, ParrotAssets>,
}

impl TowerModels<'_> {
    fn spawn(&self, commands: &mut Commands, kind: AnimalKind, parent: Entity) -> Entity {
        match kind {
            AnimalKind::Monkey => monkey::spawn_model(commands, &self.monkey, parent),
            AnimalKind::Giraffe => giraffe::spawn_model(commands, &self.giraffe, parent),
            AnimalKind::Hippo => hippo::spawn_model(commands, &self.hippo, parent),
            AnimalKind::Elephant => elephant::spawn_model(commands, &self.elephant, parent),
            AnimalKind::Snake => snake::spawn_model(commands, &self.snake, parent),
            AnimalKind::Parrot => parrot::spawn_model(commands, &self.parrot, parent),
        }
    }
}

#[derive(Component)]
struct RangeIndicator;

#[derive(Component)]
struct SwingRangeIndicator;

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
                (select_with_keys, world_click).run_if(in_state(GameState::Playing)),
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
    models: TowerModels,
) {
    commands.spawn((
        SwingRangeIndicator,
        Mesh2d(meshes.add(Annulus::new(SWING_RANGE - 1.8, SWING_RANGE))),
        MeshMaterial2d(materials.add(Color::srgba(1.0, 0.81, 0.29, 0.85))),
        Transform::from_xyz(0.0, 0.0, 1.6),
        Visibility::Hidden,
    ));
    commands.spawn((
        RangeIndicator,
        Mesh2d(meshes.add(Circle::new(1.0))),
        MeshMaterial2d(materials.add(Color::srgba(1.0, 1.0, 1.0, 0.15))),
        Transform::from_xyz(0.0, 0.0, 1.5),
        Visibility::Hidden,
    ));
    let preview = commands
        .spawn((
            PlacementPreview,
            Transform::from_xyz(0.0, 0.0, 5.0),
            Visibility::Hidden,
        ))
        .id();
    for kind in AnimalKind::ALL {
        let model = models.spawn(&mut commands, kind, preview);
        commands
            .entity(model)
            .insert((ModelPreview(kind), Visibility::Hidden));
    }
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

fn can_place(
    kind: AnimalKind,
    pos: Vec2,
    path: &Path,
    water: &WaterAreas,
    mut occupied: impl Iterator<Item = Vec2>,
) -> bool {
    in_play_area(pos)
        && path.distance_to(pos) >= (PATH_WIDTH + TOWER_SIZE) / 2.0
        && (kind.can_place_in_water() || !water.overlaps(pos, TOWER_SIZE / 2.0))
        && occupied.all(|center| center.distance(pos) >= TOWER_SIZE)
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
    models: TowerModels,
    path: Res<Path>,
    water: Res<WaterAreas>,
    mut placing: ResMut<Placing>,
    mut selected: ResMut<SelectedTower>,
    mut bank: ResMut<Bank>,
    towers: Query<&Transform, With<Tower>>,
    tower_entities: Query<(Entity, &Transform, &Tower)>,
    mut piles: Query<(Entity, &Transform, &mut Pile)>,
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
    if claim_pile(&mut commands, &mut bank, &mut piles, pos) {
        return;
    }

    if let Some(kind) = placing.0 {
        let cost = kind.info().cost;
        if bank.money >= cost
            && can_place(
                kind,
                pos,
                &path,
                &water,
                towers.iter().map(|tf| tf.translation.truncate()),
            )
        {
            bank.money -= cost;
            let tower = spawn_tower(&mut commands, &models, kind, pos);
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
        .find(|(_, t, _)| t.translation.truncate().distance(pos) < TOWER_SIZE / 2.0)
        .or_else(|| {
            tower_entities.iter().find(|(_, t, tower)| {
                let head = t.translation.truncate() + HEAD_OFFSET;
                (tower.kind == AnimalKind::Giraffe && head.distance(pos) < 24.0)
                    || (matches!(
                        tower.kind,
                        AnimalKind::Monkey
                            | AnimalKind::Hippo
                            | AnimalKind::Elephant
                            | AnimalKind::Snake
                    ) && t.translation.truncate().distance(pos) < 33.0)
            })
        })
        .map(|(e, _, _)| e);
    if selected.0.is_some() {
        sfx.write(PlaySfx(Sfx::Select));
    }
}

fn spawn_tower(
    commands: &mut Commands,
    models: &TowerModels,
    kind: AnimalKind,
    pos: Vec2,
) -> Entity {
    let stats = kind.info().base;
    let entity = commands
        .spawn((
            GameEntity,
            Tower { kind },
            stats,
            Transform::from_translation(pos.extend(2.0)),
            Visibility::Inherited,
        ))
        .id();
    if kind.digestion_capacity().is_some() {
        commands.entity(entity).insert(Digestion::default());
    }
    match kind {
        AnimalKind::Monkey => {
            commands.entity(entity).insert(Monkey::default());
        }
        AnimalKind::Giraffe => {
            commands.entity(entity).insert(Giraffe::default());
        }
        AnimalKind::Hippo => {
            commands.entity(entity).insert(Hippo::default());
        }
        AnimalKind::Elephant => {
            commands.entity(entity).insert(Elephant::default());
        }
        AnimalKind::Snake => {
            commands.entity(entity).insert(Snake::default());
        }
        AnimalKind::Parrot => {
            commands.entity(entity).insert(Parrot::default());
        }
    }
    models.spawn(commands, kind, entity);
    entity
}

pub fn sell_value(kind: AnimalKind) -> u32 {
    (kind.info().cost as f32 * 0.70).round() as u32
}

pub fn sell_tower(commands: &mut Commands, entity: Entity, tower: &Tower, bank: &mut Bank) {
    bank.money += sell_value(tower.kind);
    commands.entity(entity).despawn();
}

fn update_indicators(
    state: Res<State<GameState>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    placing: Res<Placing>,
    selected: Res<SelectedTower>,
    path: Res<Path>,
    water: Res<WaterAreas>,
    bank: Res<Bank>,
    towers: Query<&Transform, With<Tower>>,
    tower_stats: Query<(&Transform, &TowerStats, &Tower)>,
    mut preview: Single<
        (&mut Transform, &mut Visibility),
        (
            With<PlacementPreview>,
            Without<Tower>,
            Without<RangeIndicator>,
            Without<SwingRangeIndicator>,
            Without<ModelPreview>,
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
            Without<SwingRangeIndicator>,
            Without<ModelPreview>,
        ),
    >,
    mut swing_range: Single<
        (&mut Transform, &mut Visibility),
        (
            With<SwingRangeIndicator>,
            Without<Tower>,
            Without<PlacementPreview>,
            Without<RangeIndicator>,
            Without<ModelPreview>,
        ),
    >,
    mut model_previews: Query<
        (&ModelPreview, &mut Visibility),
        (
            Without<PlacementPreview>,
            Without<RangeIndicator>,
            Without<SwingRangeIndicator>,
        ),
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let playing = *state.get() == GameState::Playing;
    let cursor = cursor_world_pos(&window, *camera);
    let (p_tf, p_vis) = &mut *preview;
    let (r_tf, r_vis, r_mat) = &mut *range;
    let (s_tf, s_vis) = &mut *swing_range;
    **s_vis = Visibility::Hidden;

    let placing_at = placing.0.filter(|_| playing).zip(cursor);
    for (model, mut visibility) in &mut model_previews {
        let visible = placing_at.is_some_and(|(kind, _)| kind == model.0);
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Some((kind, pos)) = placing_at {
        let ok = bank.money >= kind.info().cost
            && can_place(
                kind,
                pos,
                &path,
                &water,
                towers.iter().map(|tf| tf.translation.truncate()),
            );
        if kind == AnimalKind::Giraffe {
            s_tf.translation = pos.extend(1.6);
            **s_vis = Visibility::Visible;
        }
        p_tf.translation = pos.extend(5.0);
        **p_vis = Visibility::Visible;

        r_tf.translation = pos.extend(1.5);
        r_tf.scale = Vec3::splat(kind.info().base.range);
        **r_vis = Visibility::Visible;
        if let Some(mut mat) = materials.get_mut(&r_mat.0) {
            mat.color = if !ok {
                Color::srgba(1.0, 0.2, 0.2, 0.2)
            } else if kind == AnimalKind::Giraffe {
                Color::srgba(1.0, 0.48, 0.73, 0.16)
            } else {
                Color::srgba(1.0, 1.0, 1.0, 0.15)
            };
        }
        return;
    }

    **p_vis = Visibility::Hidden;
    match selected.0.and_then(|e| tower_stats.get(e).ok()) {
        Some((tf, stats, tower)) if playing => {
            r_tf.translation = tf.translation.truncate().extend(1.5);
            r_tf.scale = Vec3::splat(stats.range);
            **r_vis = Visibility::Visible;
            if let Some(mut mat) = materials.get_mut(&r_mat.0) {
                mat.color = if tower.kind == AnimalKind::Giraffe {
                    s_tf.translation = tf.translation.truncate().extend(1.6);
                    **s_vis = Visibility::Visible;
                    Color::srgba(1.0, 0.48, 0.73, 0.16)
                } else {
                    Color::srgba(1.0, 1.0, 1.0, 0.15)
                };
            }
        }
        _ => **r_vis = Visibility::Hidden,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hippo_can_use_water_but_still_needs_space_away_from_the_path() {
        let path = Path(vec![Vec2::new(-200.0, 0.0), Vec2::new(200.0, 0.0)]);
        let water = WaterAreas(vec![Rect::from_corners(
            Vec2::new(-80.0, 0.0),
            Vec2::new(80.0, 130.0),
        )]);
        let in_water = Vec2::new(0.0, 70.0);
        assert!(can_place(
            AnimalKind::Hippo,
            in_water,
            &path,
            &water,
            [].into_iter()
        ));
        assert!(!can_place(
            AnimalKind::Monkey,
            in_water,
            &path,
            &water,
            [].into_iter()
        ));
        assert!(can_place(
            AnimalKind::Monkey,
            Vec2::new(120.0, 70.0),
            &path,
            &water,
            [].into_iter()
        ));
        assert!(!can_place(
            AnimalKind::Hippo,
            in_water,
            &path,
            &water,
            [in_water].into_iter()
        ));
        assert!(!can_place(
            AnimalKind::Hippo,
            Vec2::ZERO,
            &path,
            &water,
            [].into_iter()
        ));
    }
}
