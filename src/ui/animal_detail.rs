//! Detail view of one animal: full body on a little stage, description,
//! stats, strengths and weaknesses. Arrows switch between the animals.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use super::animals_panel::{CARD_BG, MINUS, PLUS, spawn_specials, spawn_stats};
use super::menu::MenuModal;
use super::{GOLD, MENU_BORDER, MENU_WOOD, TEXT_SHADOW, menu_button, spawn_modal};
use crate::GameState;
use crate::animal_bodies::{STAGE_LAYER, animate_bodies, spawn_backdrop, spawn_body};
use crate::config::AnimalKind;
use crate::i18n::{Key, Lang, t};
use crate::settings::Settings;
use crate::tower::AnimalSprites;

/// Stage size in world units; rendered at twice the resolution.
const STAGE: f32 = 440.0;
/// The stage lives far away from the game world.
const STAGE_ORIGIN: Vec3 = Vec3::new(20_000.0, 0.0, 0.0);
const SKY: Color = Color::srgb(0.74, 0.88, 0.96);

/// Index into `AnimalKind::ALL` of the animal shown in the detail view.
#[derive(Resource, Default)]
pub struct DetailAnimal(pub Option<usize>);

#[derive(Resource)]
struct StageImage(Handle<Image>);

impl FromWorld for StageImage {
    fn from_world(world: &mut World) -> Self {
        let size = (STAGE * 2.0) as u32;
        let mut image = Image::new_target_texture(size, size, TextureFormat::Rgba8UnormSrgb, None);
        image.asset_usage = RenderAssetUsages::RENDER_WORLD;
        StageImage(world.resource_mut::<Assets<Image>>().add(image))
    }
}

#[derive(Component)]
struct DetailPanel;

/// Camera, backdrop and animal of the stage.
#[derive(Component)]
struct StagePart;

#[derive(Component)]
struct StageAnimal(f32);

#[derive(Component)]
struct DetailContent;

#[derive(Component)]
struct Dot(usize);

pub struct AnimalDetailPlugin;

impl Plugin for AnimalDetailPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DetailAnimal>()
            .init_resource::<StageImage>()
            .add_systems(
                OnExit(GameState::Menu),
                |mut detail: ResMut<DetailAnimal>| {
                    detail.0 = None;
                },
            )
            .add_systems(
                Update,
                (
                    keyboard,
                    sync_detail.run_if(resource_changed::<DetailAnimal>),
                    pop_animal,
                    animate_bodies,
                )
                    .chain()
                    .run_if(in_state(GameState::Menu)),
            );
    }
}

fn keyboard(keys: Res<ButtonInput<KeyCode>>, mut detail: ResMut<DetailAnimal>) {
    let Some(i) = detail.0 else {
        return;
    };
    let n = AnimalKind::ALL.len();
    if keys.just_pressed(KeyCode::Escape) {
        detail.0 = None;
    } else if keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) {
        detail.0 = Some((i + 1) % n);
    } else if keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) {
        detail.0 = Some((i + n - 1) % n);
    }
}

fn sync_detail(
    mut commands: Commands,
    detail: Res<DetailAnimal>,
    settings: Res<Settings>,
    sprites: Res<AnimalSprites>,
    stage_image: Res<StageImage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    panels: Query<Entity, With<DetailPanel>>,
    stage: Query<Entity, With<StagePart>>,
    animals: Query<Entity, With<StageAnimal>>,
    contents: Query<Entity, With<DetailContent>>,
    mut dots: Query<(&Dot, &mut BackgroundColor)>,
) {
    let Some(index) = detail.0 else {
        for e in panels.iter().chain(stage.iter()) {
            commands.entity(e).despawn();
        }
        return;
    };
    let kind = AnimalKind::ALL[index];
    let lang = settings.lang;

    let content = if let Some(content) = contents.iter().next() {
        commands.entity(content).despawn_children();
        content
    } else {
        spawn_stage(&mut commands, &stage_image, &mut meshes, &mut materials);
        open_panel(&mut commands, &stage_image, lang)
    };
    fill_content(&mut commands, content, kind, lang);
    for (dot, mut bg) in &mut dots {
        bg.0 = dot_color(dot.0 == index);
    }

    for e in &animals {
        commands.entity(e).despawn();
    }
    let root = commands
        .spawn((
            StagePart,
            StageAnimal(0.0),
            Transform::from_translation(STAGE_ORIGIN).with_scale(Vec3::splat(0.01)),
            Visibility::default(),
        ))
        .id();
    spawn_body(
        &mut commands,
        &mut meshes,
        &mut materials,
        root,
        kind,
        sprites.get(kind),
    );
}

fn dot_color(active: bool) -> Color {
    if active {
        GOLD
    } else {
        Color::srgba(1.0, 1.0, 1.0, 0.25)
    }
}

/// Bouncy entrance of a newly shown animal.
fn pop_animal(time: Res<Time<Real>>, mut q: Query<(&mut StageAnimal, &mut Transform)>) {
    for (mut anim, mut tf) in &mut q {
        if anim.0 >= 1.0 {
            continue;
        }
        anim.0 = (anim.0 + time.delta_secs() / 0.4).min(1.0);
        let t = anim.0;
        let c = 1.7;
        let s = 1.0 + (c + 1.0) * (t - 1.0).powi(3) + c * (t - 1.0).powi(2);
        tf.scale = Vec3::splat(s.max(0.01));
    }
}

fn spawn_stage(
    commands: &mut Commands,
    image: &StageImage,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
) {
    let layer = RenderLayers::layer(STAGE_LAYER);
    commands.spawn((
        StagePart,
        Camera2d,
        Camera {
            order: -10,
            clear_color: ClearColorConfig::Custom(SKY),
            ..default()
        },
        RenderTarget::Image(image.0.clone().into()),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: STAGE,
                height: STAGE,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_translation(STAGE_ORIGIN),
        layer,
    ));
    let backdrop = commands
        .spawn((
            StagePart,
            Transform::from_translation(STAGE_ORIGIN),
            Visibility::default(),
        ))
        .id();
    spawn_backdrop(commands, meshes, materials, backdrop);
}

fn arrow(commands: &mut Commands, parent: Entity, label: &str, step: usize) {
    menu_button(
        commands,
        parent,
        (super::text(label, 52.0), TEXT_SHADOW),
        MENU_WOOD,
        60.0,
        76.0,
    )
    .insert(UiTransform::default())
    .observe(
        move |click: On<PointerClick>, mut detail: ResMut<DetailAnimal>| {
            if click.button == PointerButton::Primary
                && let Some(i) = detail.0
            {
                detail.0 = Some((i + step) % AnimalKind::ALL.len());
            }
        },
    );
}

/// Opens the dialog and returns the container for the animal-specific content.
fn open_panel(commands: &mut Commands, image: &StageImage, lang: Lang) -> Entity {
    let panel = spawn_modal(
        commands,
        (
            DetailPanel,
            MenuModal,
            DespawnOnExit(GameState::Menu),
            GlobalZIndex(60),
        ),
        1200.0,
    );
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(18),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    let n = AnimalKind::ALL.len();
    arrow(commands, row, "‹", n - 1);
    commands.spawn((
        ImageNode::new(image.0.clone()),
        Node {
            width: px(STAGE),
            height: px(STAGE),
            border: UiRect::all(px(4)),
            border_radius: BorderRadius::all(px(16)),
            flex_shrink: 0.0,
            ..default()
        },
        BorderColor::all(MENU_BORDER),
        ChildOf(row),
    ));
    let content = commands
        .spawn((
            DetailContent,
            Node {
                width: px(560),
                min_height: px(STAGE),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            },
            ChildOf(row),
        ))
        .id();
    arrow(commands, row, "›", 1);

    // Footer: position dots and back button.
    let dots = commands
        .spawn((
            Node {
                column_gap: px(10),
                margin: UiRect::top(px(4)),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    for i in 0..n {
        commands
            .spawn((
                Dot(i),
                Node {
                    width: px(14),
                    height: px(14),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(dot_color(false)),
                ChildOf(dots),
            ))
            .observe(
                move |click: On<PointerClick>, mut detail: ResMut<DetailAnimal>| {
                    if click.button == PointerButton::Primary {
                        detail.0 = Some(i);
                    }
                },
            );
    }
    menu_button(
        commands,
        panel,
        t(Key::Back, lang, 24.0),
        MENU_WOOD,
        220.0,
        50.0,
    )
    .observe(
        |click: On<PointerClick>, mut detail: ResMut<DetailAnimal>| {
            if click.button == PointerButton::Primary {
                detail.0 = None;
            }
        },
    );
    content
}

fn fill_content(commands: &mut Commands, content: Entity, kind: AnimalKind, lang: Lang) {
    let info = kind.info();
    let index = AnimalKind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
    let header = commands
        .spawn((
            Node {
                align_items: AlignItems::Baseline,
                column_gap: px(16),
                ..default()
            },
            ChildOf(content),
        ))
        .id();
    commands.spawn((
        t(Key::AnimalName(kind), lang, 52.0),
        TextColor(GOLD),
        TEXT_SHADOW,
        ChildOf(header),
    ));
    let muted = TextColor(Color::srgba(1.0, 1.0, 1.0, 0.7));
    commands.spawn((t(Key::Cost(info.cost), lang, 20.0), muted, ChildOf(header)));
    commands.spawn((
        t(Key::Hotkey(index + 1), lang, 20.0),
        muted,
        ChildOf(header),
    ));

    commands.spawn((t(Key::AnimalLore(kind), lang, 18.0), ChildOf(content)));

    let stats = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::all(px(12)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(CARD_BG),
            ChildOf(content),
        ))
        .id();
    spawn_stats(commands, stats, kind, lang, 17.0);
    spawn_specials(commands, stats, kind, lang);

    // Strengths and weaknesses side by side.
    let columns = commands
        .spawn((
            Node {
                column_gap: px(12),
                ..default()
            },
            ChildOf(content),
        ))
        .id();
    for (title, color, symbol, strength) in [
        (Key::Strengths, PLUS, "+", true),
        (Key::Weaknesses, MINUS, "–", false),
    ] {
        let column = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    row_gap: px(4),
                    padding: UiRect::all(px(12)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(CARD_BG),
                ChildOf(columns),
            ))
            .id();
        commands.spawn((t(title, lang, 19.0), TextColor(color), ChildOf(column)));
        for i in 0..2 {
            let key = if strength {
                Key::Strength(kind, i)
            } else {
                Key::Weakness(kind, i)
            };
            commands.spawn((
                Node {
                    column_gap: px(6),
                    ..default()
                },
                ChildOf(column),
                children![
                    (super::text(symbol, 16.0), TextColor(color)),
                    (t(key, lang, 16.0), TextColor(color)),
                ],
            ));
        }
    }

    let paths = commands
        .spawn((
            Node {
                column_gap: px(10),
                align_items: AlignItems::Baseline,
                ..default()
            },
            ChildOf(content),
        ))
        .id();
    commands.spawn((
        t(Key::UpgradePaths, lang, 17.0),
        TextColor(GOLD),
        ChildOf(paths),
    ));
    commands.spawn((t(Key::PathNames(kind), lang, 17.0), ChildOf(paths)));
}
