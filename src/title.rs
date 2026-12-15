//! Living background scene of the main menu: the animals defend a path
//! against an endless stream of fruits.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::config::{AnimalKind, FruitKind};
use crate::fruit_art::FruitArt;
use crate::i18n::{Key, tr};
use crate::map::{HEIGHT, WIDTH};
use crate::settings::Settings;
use crate::tower::{AnimalSprites, cursor_world_pos};
use crate::ui::animal_detail::DetailAnimal;
use crate::ui::menu::MenuModal;
use crate::ui::{GOLD, MENU_BORDER, MENU_PANEL, set_text};
use crate::view::MainCamera;

const ANIMAL_HEIGHT: f32 = 70.0;
const PATH_HALF: f32 = 26.0;
const MAX_FRUITS: usize = 26;
/// Menu fruits are weaker than in the game so the show keeps moving.
const HP_FACTOR: f32 = 0.35;
const SPEED_FACTOR: f32 = 0.6;

/// Center line of the menu path.
fn path_y(x: f32) -> f32 {
    -232.0 + 18.0 * (x / 150.0).sin()
}

#[derive(Resource)]
struct SceneAssets {
    circle: Handle<Mesh>,
    mats: HashMap<&'static str, Handle<ColorMaterial>>,
    shots: HashMap<AnimalKind, Handle<ColorMaterial>>,
    juice: HashMap<FruitKind, Handle<ColorMaterial>>,
}

impl SceneAssets {
    fn mat(&self, name: &str) -> Handle<ColorMaterial> {
        self.mats[name].clone()
    }
}

/// Small deterministic random generator (xorshift).
#[derive(Resource)]
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % 10_000) as f32 / 10_000.0
    }

    fn range(&mut self, min: f32, max: f32) -> f32 {
        min + self.next() * (max - min)
    }
}

#[derive(Resource)]
struct Spawner(Timer);

#[derive(Component)]
struct Parallax {
    base: Vec2,
    depth: f32,
}

#[derive(Component)]
struct MenuAnimal {
    kind: AnimalKind,
    base: Vec2,
    cooldown: Timer,
    phase: f32,
    recoil: f32,
    hover: f32,
    tilt: f32,
}

#[derive(Component)]
struct MenuFruit {
    kind: FruitKind,
    hp: f32,
    x: f32,
    phase: f32,
}

#[derive(Component)]
struct Shot {
    target: Entity,
    damage: f32,
    splash: f32,
}

#[derive(Component)]
struct Particle {
    vel: Vec2,
    life: f32,
    size: f32,
}

#[derive(Component)]
struct Drift {
    vel: Vec2,
    spin: f32,
}

#[derive(Component)]
struct RangeRing;

#[derive(Component)]
struct Tooltip;

#[derive(Component)]
enum TooltipText {
    Name,
    Desc,
    Cost,
    Hint,
}

pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Rng(0x9e37_79b9))
            .insert_resource(Spawner(Timer::from_seconds(0.9, TimerMode::Repeating)))
            .init_resource::<SceneAssets>()
            .add_systems(OnEnter(crate::GameState::Menu), spawn_scene)
            .add_systems(
                Update,
                (
                    parallax,
                    spawn_fruits,
                    move_fruits,
                    animate_animals,
                    move_shots,
                    kill_fruits,
                    particles,
                    drift,
                    hover_animals,
                )
                    .chain()
                    .run_if(in_state(crate::GameState::Menu)),
            );
    }
}

impl FromWorld for SceneAssets {
    fn from_world(world: &mut World) -> Self {
        let circle = world.resource_mut::<Assets<Mesh>>().add(Circle::new(1.0));
        let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
        create_assets(circle, &mut materials)
    }
}

fn create_assets(circle: Handle<Mesh>, materials: &mut Assets<ColorMaterial>) -> SceneAssets {
    let colors: [(&str, Color); 19] = [
        ("ground_light", Color::srgb(0.4, 0.66, 0.33)),
        ("ground_dark", Color::srgb(0.31, 0.55, 0.27)),
        ("path_edge", Color::srgb(0.66, 0.55, 0.37)),
        ("path", Color::srgb(0.8, 0.7, 0.5)),
        ("pebble", Color::srgb(0.7, 0.6, 0.43)),
        ("flower_white", Color::srgb(0.98, 0.97, 0.92)),
        ("flower_yellow", Color::srgb(1.0, 0.85, 0.3)),
        ("flower_pink", Color::srgb(0.98, 0.6, 0.72)),
        ("flower_blue", Color::srgb(0.6, 0.75, 1.0)),
        ("flower_center", Color::srgb(0.95, 0.65, 0.15)),
        ("bush_outline", Color::srgb(0.17, 0.36, 0.15)),
        ("bush", Color::srgb(0.25, 0.5, 0.2)),
        ("bush_light", Color::srgb(0.33, 0.6, 0.26)),
        ("tree_outline", Color::srgb(0.13, 0.3, 0.13)),
        ("tree", Color::srgb(0.2, 0.44, 0.18)),
        ("shadow", Color::srgba(0.0, 0.0, 0.0, 0.18)),
        ("cloud", Color::srgba(0.0, 0.05, 0.0, 0.07)),
        ("leaf", Color::srgb(0.45, 0.72, 0.25)),
        ("range", Color::srgba(1.0, 1.0, 1.0, 0.13)),
    ];
    let mats = colors
        .into_iter()
        .map(|(name, color)| (name, materials.add(color)))
        .collect();
    let shots = AnimalKind::ALL
        .into_iter()
        .map(|k| (k, materials.add(projectile_color(k))))
        .collect();
    let juice = [
        FruitKind::Grape,
        FruitKind::Strawberry,
        FruitKind::Banana,
        FruitKind::Apple,
        FruitKind::Pineapple,
        FruitKind::Watermelon,
    ]
    .into_iter()
    .map(|k| (k, materials.add(k.stats().color)))
    .collect();
    SceneAssets {
        circle,
        mats,
        shots,
        juice,
    }
}

/// Ellipse made from the shared unit circle.
fn blob(
    commands: &mut Commands,
    a: &SceneAssets,
    material: Handle<ColorMaterial>,
    pos: Vec3,
    size: Vec2,
) -> Entity {
    commands
        .spawn((
            DespawnOnExit(crate::GameState::Menu),
            Mesh2d(a.circle.clone()),
            MeshMaterial2d(material),
            Transform::from_translation(pos).with_scale(size.extend(1.0)),
        ))
        .id()
}

fn spawn_scene(
    mut commands: Commands,
    a: Res<SceneAssets>,
    sprites: Res<AnimalSprites>,
    art: Res<FruitArt>,
    mut rng: ResMut<Rng>,
) {
    let c = &mut commands;
    let half = Vec2::new(WIDTH, HEIGHT) / 2.0;

    // Grass patches.
    for i in 0..16 {
        let mat = if i % 2 == 0 {
            "ground_light"
        } else {
            "ground_dark"
        };
        let pos = Vec2::new(rng.range(-half.x, half.x), rng.range(-half.y, half.y));
        let size = Vec2::new(rng.range(70.0, 160.0), rng.range(30.0, 60.0));
        blob(c, &a, a.mat(mat), pos.extend(-5.0), size);
    }

    // Path: edge and fill, made from overlapping circles for soft curves.
    let mut x = -half.x - 40.0;
    while x <= half.x + 40.0 {
        let p = Vec2::new(x, path_y(x));
        blob(
            c,
            &a,
            a.mat("path_edge"),
            p.extend(-2.0),
            Vec2::splat(PATH_HALF + 4.0),
        );
        blob(c, &a, a.mat("path"), p.extend(-1.9), Vec2::splat(PATH_HALF));
        x += 6.0;
    }
    for _ in 0..30 {
        let x = rng.range(-half.x, half.x);
        let y = path_y(x) + rng.range(-PATH_HALF + 6.0, PATH_HALF - 6.0);
        let s = rng.range(2.0, 4.0);
        blob(
            c,
            &a,
            a.mat("pebble"),
            Vec3::new(x, y, -1.8),
            Vec2::new(s * 1.3, s),
        );
    }

    // Flowers away from the path.
    let flowers = [
        "flower_white",
        "flower_yellow",
        "flower_pink",
        "flower_blue",
    ];
    for i in 0..34 {
        let x = rng.range(-half.x + 20.0, half.x - 20.0);
        let y = rng.range(-half.y + 10.0, half.y - 10.0);
        if (y - path_y(x)).abs() < PATH_HALF + 14.0 {
            continue;
        }
        let r = rng.range(3.0, 5.0);
        for k in 0..5 {
            let off = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 5.0) * r;
            blob(
                c,
                &a,
                a.mat(flowers[i % flowers.len()]),
                Vec3::new(x + off.x, y + off.y, -1.0),
                Vec2::splat(r * 0.75),
            );
        }
        blob(
            c,
            &a,
            a.mat("flower_center"),
            Vec3::new(x, y, -0.99),
            Vec2::splat(r * 0.55),
        );
    }

    // Bushes.
    for (pos, scale) in [
        (Vec2::new(-590.0, 40.0), 1.0),
        (Vec2::new(600.0, 30.0), 1.15),
        (Vec2::new(-330.0, 120.0), 0.7),
        (Vec2::new(360.0, 140.0), 0.8),
        (Vec2::new(250.0, -330.0), 0.9),
        (Vec2::new(560.0, -330.0), 1.0),
        (Vec2::new(-20.0, -335.0), 0.6),
    ] {
        spawn_bush(c, &a, pos, scale);
    }

    // Tree tops framing the upper corners (foreground).
    for (pos, r) in [
        (Vec2::new(-660.0, 330.0), 120.0),
        (Vec2::new(-505.0, 380.0), 80.0),
        (Vec2::new(670.0, 320.0), 130.0),
        (Vec2::new(510.0, 385.0), 75.0),
    ] {
        spawn_tree(c, &a, pos, r);
    }

    // Slowly passing cloud shadows.
    for i in 0..3 {
        let e = blob(
            c,
            &a,
            a.mat("cloud"),
            Vec3::new(-500.0 + i as f32 * 480.0, rng.range(-200.0, 250.0), 8.0),
            Vec2::new(rng.range(180.0, 260.0), rng.range(80.0, 120.0)),
        );
        c.entity(e).insert(Drift {
            vel: Vec2::new(14.0, 0.0),
            spin: 0.0,
        });
    }

    // Falling leaves.
    for _ in 0..12 {
        let pos = Vec3::new(rng.range(-half.x, half.x), rng.range(-half.y, half.y), 9.0);
        let e = blob(c, &a, a.mat("leaf"), pos, Vec2::new(7.0, 3.5));
        c.entity(e).insert(Drift {
            vel: Vec2::new(rng.range(15.0, 35.0), rng.range(-30.0, -15.0)),
            spin: rng.range(-2.0, 2.0),
        });
    }

    // The animals, alternating above and below the path.
    for (i, kind) in AnimalKind::ALL.into_iter().enumerate() {
        let x = -590.0 + i as f32 * 90.0;
        let y = if i % 2 == 0 {
            path_y(x) + 80.0
        } else {
            (path_y(x) - 80.0).max(-318.0)
        };
        let base = Vec2::new(x, y);
        let stats = kind.info().base;
        let animal = c
            .spawn((
                DespawnOnExit(crate::GameState::Menu),
                MenuAnimal {
                    kind,
                    base,
                    cooldown: Timer::from_seconds(stats.cooldown * 1.2, TimerMode::Once),
                    phase: i as f32 * 1.3,
                    recoil: 0.0,
                    hover: 0.0,
                    tilt: 0.0,
                },
                Sprite {
                    image: sprites.get(kind),
                    custom_size: Some(Vec2::new(ANIMAL_HEIGHT * kind.aspect(), ANIMAL_HEIGHT)),
                    ..default()
                },
                Transform::from_translation(base.extend(2.0 - y * 0.001)),
            ))
            .id();
        let shadow = blob(
            c,
            &a,
            a.mat("shadow"),
            Vec3::new(0.0, -ANIMAL_HEIGHT * 0.45, -0.5),
            Vec2::new(30.0, 9.0),
        );
        c.entity(shadow).insert(ChildOf(animal));
    }

    // A few fruits already on their way, so the scene is busy from the start.
    for (x, kind) in [
        (120.0, FruitKind::Banana),
        (300.0, FruitKind::Apple),
        (-60.0, FruitKind::Grape),
        (520.0, FruitKind::Strawberry),
    ] {
        spawn_menu_fruit(c, &art, kind, x, kind.stats().hp * HP_FACTOR, &mut rng);
    }

    // Range ring of the hovered animal.
    c.spawn((
        DespawnOnExit(crate::GameState::Menu),
        RangeRing,
        Mesh2d(a.circle.clone()),
        MeshMaterial2d(a.mat("range")),
        Transform::from_xyz(0.0, 0.0, 1.5),
        Visibility::Hidden,
    ));

    spawn_tooltip(c);
}

fn spawn_bush(c: &mut Commands, a: &SceneAssets, pos: Vec2, scale: f32) {
    let lobes = [(-22.0, -4.0, 22.0), (20.0, -6.0, 20.0), (0.0, 10.0, 26.0)];
    let root = c
        .spawn((
            DespawnOnExit(crate::GameState::Menu),
            Parallax {
                base: pos,
                depth: 5.0,
            },
            Transform::from_translation(pos.extend(0.5)).with_scale(Vec3::splat(scale)),
            Visibility::default(),
        ))
        .id();
    let shadow = blob(
        c,
        a,
        a.mat("shadow"),
        Vec3::new(0.0, -18.0, -0.1),
        Vec2::new(48.0, 12.0),
    );
    c.entity(shadow).insert(ChildOf(root));
    for (layer, mat, grow) in [(0.0, "bush_outline", 4.0), (0.01, "bush", 0.0)] {
        for (x, y, r) in lobes {
            let e = blob(
                c,
                a,
                a.mat(mat),
                Vec3::new(x, y, layer),
                Vec2::splat(r + grow),
            );
            c.entity(e).insert(ChildOf(root));
        }
    }
    let shine = blob(
        c,
        a,
        a.mat("bush_light"),
        Vec3::new(-6.0, 18.0, 0.02),
        Vec2::new(12.0, 7.0),
    );
    c.entity(shine).insert(ChildOf(root));
}

fn spawn_tree(c: &mut Commands, a: &SceneAssets, pos: Vec2, r: f32) {
    let root = c
        .spawn((
            DespawnOnExit(crate::GameState::Menu),
            Parallax {
                base: pos,
                depth: 14.0,
            },
            Transform::from_translation(pos.extend(6.0)),
            Visibility::default(),
        ))
        .id();
    let parts = [
        ("shadow", Vec3::new(10.0, -16.0, 0.0), r * 1.02),
        ("tree_outline", Vec3::new(0.0, 0.0, 0.01), r + 6.0),
        ("tree", Vec3::new(0.0, 0.0, 0.02), r),
        ("bush_light", Vec3::new(-r * 0.3, r * 0.3, 0.03), r * 0.35),
    ];
    for (mat, offset, size) in parts {
        let e = blob(c, a, a.mat(mat), offset, Vec2::splat(size));
        c.entity(e).insert(ChildOf(root));
    }
}

fn spawn_tooltip(c: &mut Commands) {
    let line = |kind: TooltipText, size: f32, color: Color| {
        (kind, crate::ui::text("", size), TextColor(color))
    };
    c.spawn((
        DespawnOnExit(crate::GameState::Menu),
        Tooltip,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            width: px(250),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        BackgroundColor(MENU_PANEL),
        BorderColor::all(MENU_BORDER),
        GlobalZIndex(20),
        Visibility::Hidden,
        children![
            line(TooltipText::Name, 24.0, GOLD),
            line(TooltipText::Desc, 16.0, Color::WHITE),
            line(TooltipText::Cost, 18.0, GOLD),
            line(TooltipText::Hint, 14.0, Color::srgba(1.0, 1.0, 1.0, 0.6)),
        ],
    ));
}

fn spawn_menu_fruit(
    commands: &mut Commands,
    art: &FruitArt,
    kind: FruitKind,
    x: f32,
    hp: f32,
    rng: &mut Rng,
) {
    let fruit = commands
        .spawn((
            DespawnOnExit(crate::GameState::Menu),
            MenuFruit {
                kind,
                hp,
                x,
                phase: rng.range(0.0, 6.0),
            },
            Transform::from_xyz(x, path_y(x), 1.0),
            Visibility::default(),
        ))
        .id();
    art.attach(commands, fruit, kind);
}

fn parallax(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    time: Res<Time>,
    mut smooth: Local<Vec2>,
    mut q: Query<(&Parallax, &mut Transform)>,
) {
    let target = cursor_world_pos(&window, *camera)
        .map(|p| (p / Vec2::new(WIDTH / 2.0, HEIGHT / 2.0)).clamp(-Vec2::ONE, Vec2::ONE))
        .unwrap_or(Vec2::ZERO);
    let current = *smooth;
    *smooth = current + (target - current) * (time.delta_secs() * 4.0).min(1.0);
    for (p, mut tf) in &mut q {
        let pos = p.base - *smooth * p.depth;
        tf.translation.x = pos.x;
        tf.translation.y = pos.y;
    }
}

fn spawn_fruits(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<FruitArt>,
    mut spawner: ResMut<Spawner>,
    mut rng: ResMut<Rng>,
    fruits: Query<(), With<MenuFruit>>,
) {
    if !spawner.0.tick(time.delta()).just_finished() || fruits.iter().count() >= MAX_FRUITS {
        return;
    }
    let weights = [
        (FruitKind::Grape, 30.0),
        (FruitKind::Strawberry, 25.0),
        (FruitKind::Banana, 18.0),
        (FruitKind::Apple, 14.0),
        (FruitKind::Pineapple, 9.0),
        (FruitKind::Watermelon, 3.0),
    ];
    let total: f32 = weights.iter().map(|w| w.1).sum();
    let mut roll = rng.next() * total;
    let kind = weights
        .iter()
        .find(|(_, w)| {
            roll -= w;
            roll <= 0.0
        })
        .map_or(FruitKind::Grape, |w| w.0);
    let x = WIDTH / 2.0 + 40.0;
    spawn_menu_fruit(
        &mut commands,
        &art,
        kind,
        x,
        kind.stats().hp * HP_FACTOR,
        &mut rng,
    );
}

fn move_fruits(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut MenuFruit, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (e, mut fruit, mut tf) in &mut q {
        let s = fruit.kind.stats();
        fruit.x -= s.speed * SPEED_FACTOR * time.delta_secs();
        if fruit.x < -WIDTH / 2.0 - 60.0 {
            commands.entity(e).despawn();
            continue;
        }
        // Little hops while walking.
        let hop = (t * 9.0 + fruit.phase).sin();
        tf.translation.x = fruit.x;
        tf.translation.y = path_y(fruit.x) + hop.abs() * 4.0;
        tf.rotation = Quat::from_rotation_z(hop * 0.08);
        tf.scale = Vec3::new(1.0 + hop.abs() * -0.04, 1.0 + hop.abs() * 0.05, 1.0);
    }
}

fn animate_animals(
    mut commands: Commands,
    time: Res<Time>,
    a: Res<SceneAssets>,
    mut animals: Query<(&mut MenuAnimal, &mut Transform)>,
    fruits: Query<(Entity, &MenuFruit, &Transform), Without<MenuAnimal>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    for (mut animal, mut tf) in &mut animals {
        let kind = animal.kind;
        let stats = kind.info().base;
        let range = stats.range * 1.3;
        let pos = animal.base;
        // Furthest along = smallest x.
        let target = fruits
            .iter()
            .filter(|(_, _, f)| f.translation.truncate().distance(pos) <= range)
            .min_by(|a, b| a.1.x.total_cmp(&b.1.x));

        let mut tilt_target = 0.0;
        if let Some((target, _, ftf)) = target {
            let dir = ftf.translation.truncate() - pos;
            tilt_target = (-dir.x / dir.length().max(1.0) * 0.25).clamp(-0.25, 0.25);
            if animal.cooldown.tick(time.delta()).is_finished() {
                animal.cooldown = Timer::from_seconds(stats.cooldown * 1.2, TimerMode::Once);
                animal.recoil = 1.0;
                commands.spawn((
                    DespawnOnExit(crate::GameState::Menu),
                    Shot {
                        target,
                        damage: stats.damage.max(0.8),
                        splash: stats.splash,
                    },
                    Mesh2d(a.circle.clone()),
                    MeshMaterial2d(a.shots[&kind].clone()),
                    Transform::from_translation(pos.extend(3.0)).with_scale(Vec3::splat(5.0)),
                ));
            }
        }
        animal.recoil = (animal.recoil - dt * 4.0).max(0.0);
        animal.tilt += (tilt_target - animal.tilt) * (dt * 6.0).min(1.0);

        let bob = (t * 2.2 + animal.phase).sin();
        let scale = 1.0 + 0.04 * bob + 0.12 * animal.recoil + 0.15 * animal.hover;
        tf.translation.x = pos.x;
        tf.translation.y = pos.y + bob * 2.5 + animal.hover * 6.0;
        tf.scale = Vec3::new(scale, scale * (1.0 - 0.06 * animal.recoil), 1.0);
        tf.rotation = Quat::from_rotation_z(animal.tilt);
    }
}

fn move_shots(
    mut commands: Commands,
    time: Res<Time>,
    a: Res<SceneAssets>,
    mut rng: ResMut<Rng>,
    mut shots: Query<(Entity, &Shot, &mut Transform), Without<MenuFruit>>,
    mut fruits: Query<(&mut MenuFruit, &Transform)>,
) {
    for (e, shot, mut tf) in &mut shots {
        let Ok((_, target_tf)) = fruits.get(shot.target) else {
            commands.entity(e).despawn();
            continue;
        };
        let target = target_tf.translation.truncate();
        let pos = tf.translation.truncate();
        let step = 520.0 * time.delta_secs();
        if pos.distance(target) > step {
            tf.translation += ((target - pos).normalize() * step).extend(0.0);
            continue;
        }
        commands.entity(e).despawn();
        if shot.splash > 0.0 {
            for (mut fruit, ftf) in &mut fruits {
                if ftf.translation.truncate().distance(target) <= shot.splash {
                    fruit.hp -= shot.damage;
                }
            }
        } else if let Ok((mut fruit, _)) = fruits.get_mut(shot.target) {
            fruit.hp -= shot.damage;
        }
        if let Ok((fruit, _)) = fruits.get(shot.target) {
            burst(&mut commands, &a, &mut rng, target, fruit.kind, 3);
        }
    }
}

fn burst(
    commands: &mut Commands,
    a: &SceneAssets,
    rng: &mut Rng,
    pos: Vec2,
    kind: FruitKind,
    count: usize,
) {
    for _ in 0..count {
        let dir = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU));
        let size = rng.range(2.5, 5.0);
        commands.spawn((
            DespawnOnExit(crate::GameState::Menu),
            Particle {
                vel: dir * rng.range(60.0, 180.0),
                life: 1.0,
                size,
            },
            Mesh2d(a.circle.clone()),
            MeshMaterial2d(a.juice[&kind].clone()),
            Transform::from_translation(pos.extend(4.0)).with_scale(Vec3::splat(size)),
        ));
    }
}

fn kill_fruits(
    mut commands: Commands,
    a: Res<SceneAssets>,
    art: Res<FruitArt>,
    mut rng: ResMut<Rng>,
    fruits: Query<(Entity, &MenuFruit)>,
) {
    for (e, fruit) in &fruits {
        if fruit.hp > 0.0 {
            continue;
        }
        commands.entity(e).despawn();
        let pos = Vec2::new(fruit.x, path_y(fruit.x));
        burst(&mut commands, &a, &mut rng, pos, fruit.kind, 9);
        if let Some((kind, count)) = fruit.kind.stats().splits_into {
            for i in 0..count {
                let x = fruit.x + i as f32 * 16.0;
                spawn_menu_fruit(
                    &mut commands,
                    &art,
                    kind,
                    x,
                    kind.stats().hp * HP_FACTOR,
                    &mut rng,
                );
            }
        }
    }
}

fn particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Particle, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut tf) in &mut q {
        p.life -= dt * 2.2;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        p.vel *= 1.0 - (dt * 5.0).min(1.0);
        tf.translation += (p.vel * dt).extend(0.0);
        tf.scale = Vec3::splat(p.size * p.life);
    }
}

fn drift(time: Res<Time>, mut q: Query<(&Drift, &mut Transform)>) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let half = Vec2::new(WIDTH, HEIGHT) / 2.0 + 300.0;
    for (d, mut tf) in &mut q {
        let sway = (t * 1.5 + tf.translation.y * 0.05).sin() * 20.0 * d.spin.signum();
        tf.translation.x += (d.vel.x + sway * d.spin.abs().min(1.0)) * dt;
        tf.translation.y += d.vel.y * dt;
        tf.rotate_z(d.spin * dt);
        // Wrap around the screen.
        if tf.translation.x > half.x {
            tf.translation.x = -half.x;
        }
        if tf.translation.y < -half.y {
            tf.translation.y = half.y;
        }
    }
}

fn hover_animals(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    time: Res<Time>,
    settings: Res<Settings>,
    modals: Query<(), With<MenuModal>>,
    mut animals: Query<&mut MenuAnimal>,
    ring: Single<(&mut Transform, &mut Visibility), (With<RangeRing>, Without<Tooltip>)>,
    tooltip: Single<(&mut Node, &mut Visibility), (With<Tooltip>, Without<RangeRing>)>,
    mut texts: Query<(&TooltipText, &mut Text)>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut detail: ResMut<DetailAnimal>,
) {
    let cursor = cursor_world_pos(&window, *camera).filter(|_| modals.is_empty());
    let dt = time.delta_secs();
    let mut hovered = None;
    for mut animal in &mut animals {
        let over = cursor.is_some_and(|c| c.distance(animal.base) < ANIMAL_HEIGHT * 0.5);
        if over {
            hovered = Some((animal.kind, animal.base));
        }
        let target = if over { 1.0 } else { 0.0 };
        animal.hover += (target - animal.hover) * (dt * 12.0).min(1.0);
    }

    let (mut ring_tf, mut ring_vis) = ring.into_inner();
    let (mut node, mut tip_vis) = tooltip.into_inner();
    let Some((kind, pos)) = hovered else {
        ring_vis.set_if_neq(Visibility::Hidden);
        tip_vis.set_if_neq(Visibility::Hidden);
        return;
    };
    if mouse.just_pressed(MouseButton::Left) {
        detail.0 = AnimalKind::ALL.iter().position(|k| *k == kind);
    }
    let range = kind.info().base.range * 1.3;
    ring_tf.translation = pos.extend(1.5);
    ring_tf.scale = Vec3::splat(range);
    ring_vis.set_if_neq(Visibility::Inherited);
    tip_vis.set_if_neq(Visibility::Inherited);

    // World to UI coordinates (UI origin is top left), card above the animal.
    let left = (pos.x + WIDTH / 2.0 - 125.0).clamp(10.0, WIDTH - 260.0);
    let bottom = pos.y + HEIGHT / 2.0 + ANIMAL_HEIGHT * 0.6 + 10.0;
    node.left = px(left);
    node.bottom = px(bottom);

    let lang = settings.lang;
    for (part, mut text) in &mut texts {
        let key = match part {
            TooltipText::Name => Key::AnimalName(kind),
            TooltipText::Desc => Key::AnimalDesc(kind),
            TooltipText::Cost => Key::Cost(kind.info().cost),
            TooltipText::Hint => Key::ClickForDetails,
        };
        set_text(&mut text, tr(&key, lang));
    }
}

fn projectile_color(kind: AnimalKind) -> Color {
    match kind {
        AnimalKind::Monkey => Color::srgb(0.45, 0.3, 0.15),
        AnimalKind::Hippo => Color::srgb(0.6, 0.4, 0.6),
        AnimalKind::Giraffe => Color::srgb(0.95, 0.75, 0.3),
        AnimalKind::Elephant => Color::srgb(0.3, 0.6, 1.0),
        AnimalKind::Snake => Color::srgb(0.4, 0.9, 0.2),
        AnimalKind::Parrot => Color::srgb(1.0, 0.2, 0.3),
    }
}
