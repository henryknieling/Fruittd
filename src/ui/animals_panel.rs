//! Overview of all animals with their stats, strengths and weaknesses.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use super::animal_detail::DetailAnimal;
use super::{
    GOLD, MENU_GREEN, MENU_WOOD, TEXT_SHADOW, UiAnim, UiButton, make_hoverable, menu_button,
    spawn_modal,
};
use crate::GameState;
use crate::config::AnimalKind;
use crate::i18n::{Key, Lang, t};
use crate::tower::AnimalSprites;
use crate::ui::menu::MenuModal;

pub(super) const CARD_BG: Color = Color::srgb(0.25, 0.19, 0.13);
const BAR_BG: Color = Color::srgb(0.1, 0.07, 0.05);
pub(super) const PLUS: Color = Color::srgb(0.6, 0.92, 0.45);
pub(super) const MINUS: Color = Color::srgb(1.0, 0.55, 0.48);

#[derive(Component)]
struct AnimalsPanel;

pub struct AnimalsPanelPlugin;

impl Plugin for AnimalsPanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, close_with_escape);
    }
}

/// Highest base value of all animals, used to scale the stat bars.
fn max_of(f: impl Fn(AnimalKind) -> f32) -> f32 {
    AnimalKind::ALL.into_iter().map(f).fold(0.0, f32::max)
}

pub fn open_animals(commands: &mut Commands, lang: Lang, sprites: &AnimalSprites) {
    let panel = spawn_modal(
        commands,
        (
            AnimalsPanel,
            MenuModal,
            DespawnOnExit(GameState::Menu),
            GlobalZIndex(50),
        ),
        1130.0,
    );
    commands.spawn((
        t(Key::AnimalsTitle, lang, 40.0),
        TextColor(GOLD),
        TEXT_SHADOW,
        ChildOf(panel),
    ));
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(3, 1.0),
                column_gap: px(14),
                row_gap: px(14),
                width: percent(100),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    for (i, kind) in AnimalKind::ALL.into_iter().enumerate() {
        let card = spawn_card(commands, grid, kind, lang, sprites);
        let mut card = commands.entity(card);
        card.insert((
            UiButton::new(CARD_BG),
            UiTransform::default(),
            UiAnim::pop(0.05 + i as f32 * 0.04),
        ))
        .observe(
            move |click: On<PointerClick>, mut detail: ResMut<DetailAnimal>| {
                if click.button == PointerButton::Primary {
                    detail.0 = Some(i);
                }
            },
        );
        make_hoverable(&mut card);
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
        |click: On<PointerClick>,
         mut commands: Commands,
         panels: Query<Entity, With<AnimalsPanel>>| {
            if click.button == PointerButton::Primary {
                for e in &panels {
                    commands.entity(e).despawn();
                }
            }
        },
    );
}

fn spawn_card(
    commands: &mut Commands,
    grid: Entity,
    kind: AnimalKind,
    lang: Lang,
    sprites: &AnimalSprites,
) -> Entity {
    let info = kind.info();
    let card = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12)),
                row_gap: px(6),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(CARD_BG),
            ChildOf(grid),
        ))
        .id();

    // Header: sprite, name and cost.
    let header = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(12),
                margin: UiRect::bottom(px(4)),
                ..default()
            },
            ChildOf(card),
        ))
        .id();
    commands.spawn((
        ImageNode::new(sprites.get(kind)),
        Node {
            height: px(56),
            ..default()
        },
        ChildOf(header),
    ));
    let names = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
            ChildOf(header),
        ))
        .id();
    commands.spawn((
        t(Key::AnimalName(kind), lang, 24.0),
        TextColor(GOLD),
        ChildOf(names),
    ));
    commands.spawn((
        t(Key::Cost(info.cost), lang, 16.0),
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.75)),
        ChildOf(names),
    ));

    spawn_stats(commands, card, kind, lang, 15.0);
    spawn_specials(commands, card, kind, lang);

    for (symbol, key, color) in [
        ("+", Key::Strength(kind, 0), PLUS),
        ("–", Key::Weakness(kind, 0), MINUS),
    ] {
        commands.spawn((
            Node {
                column_gap: px(6),
                ..default()
            },
            ChildOf(card),
            children![
                (crate::ui::text(symbol, 16.0), TextColor(color)),
                (t(key, lang, 16.0), TextColor(color)),
            ],
        ));
    }
    card
}

/// Stat bars, scaled to the strongest animal.
pub(super) fn spawn_stats(
    commands: &mut Commands,
    parent: Entity,
    kind: AnimalKind,
    lang: Lang,
    size: f32,
) {
    let s = kind.info().base;
    let attacks = 1.0 / s.cooldown;
    let rows = [
        (
            Key::Damage,
            s.damage / max_of(|k| k.info().base.damage),
            format!("{}", s.damage),
        ),
        (
            Key::Range,
            s.range / max_of(|k| k.info().base.range),
            format!("{}", s.range),
        ),
        (
            Key::Speed,
            attacks / max_of(|k| 1.0 / k.info().base.cooldown),
            format!("{attacks:.1}/s"),
        ),
    ];
    for (key, fraction, value) in rows {
        stat_row(commands, parent, key, lang, fraction, value, size);
    }
}

/// Tags for special abilities (splash, slow, poison).
pub(super) fn spawn_specials(
    commands: &mut Commands,
    parent: Entity,
    kind: AnimalKind,
    lang: Lang,
) {
    let s = kind.info().base;
    let mut specials = Vec::new();
    if s.splash > 0.0 {
        specials.push(Key::Splash);
    }
    if s.slow.is_some() {
        specials.push(Key::Slow);
    }
    if s.poison.is_some() {
        specials.push(Key::Poison);
    }
    if !specials.is_empty() {
        let tags = commands
            .spawn((
                Node {
                    column_gap: px(6),
                    ..default()
                },
                ChildOf(parent),
            ))
            .id();
        for key in specials {
            commands.spawn((
                Node {
                    padding: UiRect::axes(px(8), px(2)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(MENU_GREEN.darker(0.12)),
                ChildOf(tags),
                children![t(key, lang, 14.0)],
            ));
        }
    }
}

fn stat_row(
    commands: &mut Commands,
    card: Entity,
    key: Key,
    lang: Lang,
    fraction: f32,
    value: String,
    size: f32,
) {
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            },
            ChildOf(card),
        ))
        .id();
    commands.spawn((
        t(key, lang, size),
        Node {
            width: px(84),
            ..default()
        },
        ChildOf(row),
    ));
    let track = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                height: px(10),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(BAR_BG),
            ChildOf(row),
        ))
        .id();
    commands.spawn((
        Node {
            width: percent((fraction * 100.0).clamp(6.0, 100.0)),
            height: percent(100),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(GOLD),
        ChildOf(track),
    ));
    commands.spawn((
        crate::ui::text(value, size),
        Node {
            width: px(52),
            justify_content: JustifyContent::End,
            ..default()
        },
        ChildOf(row),
    ));
}

fn close_with_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    panels: Query<Entity, With<AnimalsPanel>>,
    detail: Res<DetailAnimal>,
) {
    // Esc closes the detail view first.
    if keys.just_pressed(KeyCode::Escape) && detail.0.is_none() && !detail.is_changed() {
        for e in &panels {
            commands.entity(e).despawn();
        }
    }
}
