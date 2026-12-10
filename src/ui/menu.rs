use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use super::animals_panel::open_animals;
use super::fade::Transition;
use super::settings_panel::open_settings;
use super::{
    GOLD, MENU_GREEN, MENU_PANEL, MENU_WOOD, TEXT_SHADOW, UiAnim, UiButton, menu_button,
    spawn_modal,
};
use crate::GameState;
use crate::config::AnimalKind;
use crate::i18n::{Key, Lang, t};
use crate::settings::{NewRecord, Settings};
use crate::tower::AnimalSprites;
use crate::wave::Waves;

/// Dialog on top of the main menu (settings, credits). Blocks the scene hover.
#[derive(Component)]
pub struct MenuModal;

#[derive(Component)]
struct LangChip(Lang);

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), show_menu)
            .add_systems(OnEnter(GameState::GameOver), show_game_over)
            .add_systems(
                Update,
                (sync_lang_chips, play_with_enter, wiggle_heads).run_if(in_state(GameState::Menu)),
            );
    }
}

fn go_to(state: GameState) -> impl Fn(On<PointerClick>, ResMut<Transition>) {
    move |click, mut transition| {
        if click.button == PointerButton::Primary {
            transition.go(state);
        }
    }
}

fn play_with_enter(
    keys: Res<ButtonInput<KeyCode>>,
    mut transition: ResMut<Transition>,
    modals: Query<(), With<MenuModal>>,
) {
    if modals.is_empty() && keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) {
        transition.go(GameState::Playing);
    }
}

fn show_menu(mut commands: Commands, settings: Res<Settings>, sprites: Res<AnimalSprites>) {
    let lang = settings.lang;
    let root = commands
        .spawn((
            DespawnOnExit(GameState::Menu),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::top(px(40)),
                ..default()
            },
            GlobalZIndex(10),
        ))
        .id();

    commands.spawn((
        super::text("Fruittd", 128.0),
        TextColor(GOLD),
        TextShadow {
            offset: Vec2::new(0.0, 7.0),
            color: Color::srgb(0.45, 0.25, 0.08),
        },
        UiTransform::default(),
        UiAnim {
            delay: 0.1,
            bob: 5.0,
            ..default()
        },
        ChildOf(root),
    ));
    commands.spawn((
        t(Key::Tagline, lang, 24.0),
        TEXT_SHADOW,
        UiTransform::default(),
        UiAnim::pop(0.25),
        ChildOf(root),
    ));

    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(14),
                margin: UiRect::top(px(34)),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    menu_button(
        &mut commands,
        column,
        (t(Key::Play, lang, 38.0), TEXT_SHADOW),
        MENU_GREEN,
        320.0,
        74.0,
    )
    .insert(UiAnim::pop(0.35))
    .observe(go_to(GameState::Playing));
    let row = commands
        .spawn((
            Node {
                column_gap: px(14),
                ..default()
            },
            ChildOf(column),
        ))
        .id();
    menu_button(
        &mut commands,
        row,
        animal_heads(&sprites),
        MENU_WOOD,
        220.0,
        56.0,
    )
    .insert(UiAnim::pop(0.42))
    .observe(
        |click: On<PointerClick>,
         mut commands: Commands,
         settings: Res<Settings>,
         sprites: Res<AnimalSprites>| {
            if click.button == PointerButton::Primary {
                open_animals(&mut commands, settings.lang, &sprites);
            }
        },
    );
    menu_button(
        &mut commands,
        row,
        (t(Key::Settings, lang, 26.0), TEXT_SHADOW),
        MENU_WOOD,
        220.0,
        56.0,
    )
    .insert(UiAnim::pop(0.46))
    .observe(
        |click: On<PointerClick>, mut commands: Commands, settings: Res<Settings>| {
            if click.button == PointerButton::Primary {
                open_settings(
                    &mut commands,
                    &settings,
                    (MenuModal, DespawnOnExit(GameState::Menu)),
                );
            }
        },
    );
    // Browsers can't close the tab, so "Quit" only exists on desktop.
    #[cfg(not(target_arch = "wasm32"))]
    menu_button(
        &mut commands,
        column,
        (t(Key::Quit, lang, 26.0), TEXT_SHADOW),
        super::MENU_RED,
        280.0,
        56.0,
    )
    .insert(UiAnim::pop(0.49))
    .observe(
        |click: On<PointerClick>, mut exit: MessageWriter<AppExit>| {
            if click.button == PointerButton::Primary {
                exit.write(AppExit::Success);
            }
        },
    );

    // Top left: high score.
    if settings.best_wave > 0 {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(18),
                padding: UiRect::axes(px(16), px(8)),
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(20)),
                ..default()
            },
            BackgroundColor(MENU_PANEL),
            BorderColor::all(GOLD.darker(0.2)),
            UiTransform::default(),
            UiAnim::pop(0.6),
            ChildOf(root),
            children![(
                t(Key::BestWave(settings.best_wave), lang, 22.0),
                TextColor(GOLD)
            )],
        ));
    }

    // Top right: language and credits.
    let corner = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(20),
                top: px(18),
                column_gap: px(8),
                ..default()
            },
            UiTransform::default(),
            UiAnim::pop(0.6),
            ChildOf(root),
        ))
        .id();
    for (l, label) in [(Lang::De, "DE"), (Lang::En, "EN")] {
        menu_button(
            &mut commands,
            corner,
            super::text(label, 18.0),
            MENU_WOOD,
            52.0,
            40.0,
        )
        .insert(LangChip(l))
        .observe(
            move |click: On<PointerClick>, mut settings: ResMut<Settings>| {
                if click.button == PointerButton::Primary && settings.lang != l {
                    settings.lang = l;
                }
            },
        );
    }
    menu_button(
        &mut commands,
        corner,
        t(Key::Credits, lang, 18.0),
        MENU_WOOD,
        100.0,
        40.0,
    )
    .observe(
        |click: On<PointerClick>, mut commands: Commands, settings: Res<Settings>| {
            if click.button == PointerButton::Primary {
                open_credits(&mut commands, settings.lang);
            }
        },
    );
}

/// Wiggling head on the animals button.
#[derive(Component)]
struct Head(f32);

/// Button label: a little group of animal heads instead of text.
fn animal_heads(sprites: &AnimalSprites) -> impl Bundle {
    let head = |kind: AnimalKind, size: f32, phase: f32| {
        (
            Head(phase),
            ImageNode::new(sprites.get(kind)),
            Node {
                height: px(size),
                margin: UiRect::horizontal(px(-6)),
                ..default()
            },
            UiTransform::default(),
        )
    };
    (
        Node {
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
        children![
            head(AnimalKind::Monkey, 50.0, 0.0),
            (head(AnimalKind::Elephant, 64.0, 1.0), ZIndex(1)),
            head(AnimalKind::Parrot, 50.0, 2.0),
        ],
    )
}

/// The heads wiggle while the animals button is hovered.
fn wiggle_heads(
    time: Res<Time<Real>>,
    mut heads: Query<(&Head, &ChildOf, &mut UiTransform)>,
    parents: Query<&ChildOf>,
    buttons: Query<&UiButton>,
) {
    let t = time.elapsed_secs();
    for (head, parent, mut tf) in &mut heads {
        let hovered = parents
            .get(parent.parent())
            .and_then(|button| buttons.get(button.parent()))
            .is_ok_and(|b| b.is_hovered());
        let target = if hovered {
            (t * 10.0 + head.0 * 1.7).sin() * 0.18
        } else {
            0.0
        };
        let current = tf.rotation.as_radians();
        let next = current + (target - current) * (time.delta_secs() * 14.0).min(1.0);
        tf.rotation = Rot2::radians(next);
        tf.translation = Val2::px(0.0, if hovered { -4.0 } else { 0.0 });
    }
}

fn sync_lang_chips(settings: Res<Settings>, mut chips: Query<(&LangChip, &mut UiButton)>) {
    for (chip, mut button) in &mut chips {
        let base = if chip.0 == settings.lang {
            MENU_GREEN
        } else {
            MENU_WOOD
        };
        if button.base != base {
            button.base = base;
        }
    }
}

#[derive(Component)]
struct CreditsPanel;

fn open_credits(commands: &mut Commands, lang: Lang) {
    let panel = spawn_modal(
        commands,
        (
            CreditsPanel,
            MenuModal,
            DespawnOnExit(GameState::Menu),
            GlobalZIndex(50),
        ),
        480.0,
    );
    commands.spawn((
        t(Key::Credits, lang, 44.0),
        TextColor(GOLD),
        TEXT_SHADOW,
        ChildOf(panel),
    ));
    commands.spawn((
        t(Key::CreditsText, lang, 20.0),
        TextLayout::justify(Justify::Center),
        ChildOf(panel),
    ));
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
         panels: Query<Entity, With<CreditsPanel>>| {
            if click.button == PointerButton::Primary {
                for e in &panels {
                    commands.entity(e).despawn();
                }
            }
        },
    );
}

fn show_game_over(
    mut commands: Commands,
    waves: Res<Waves>,
    settings: Res<Settings>,
    record: Res<NewRecord>,
) {
    let lang = settings.lang;
    let panel = spawn_modal(
        &mut commands,
        (DespawnOnExit(GameState::GameOver), GlobalZIndex(10)),
        460.0,
    );
    commands.spawn((
        t(Key::GameOver, lang, 72.0),
        TextColor(Color::srgb(1.0, 0.35, 0.3)),
        TEXT_SHADOW,
        ChildOf(panel),
    ));
    let survived = waves.number.saturating_sub(1);
    commands.spawn((t(Key::Survived(survived), lang, 26.0), ChildOf(panel)));
    let (key, color) = if record.0 {
        (Key::NewRecord, GOLD)
    } else {
        (
            Key::BestWave(settings.best_wave),
            Color::srgba(1.0, 1.0, 1.0, 0.7),
        )
    };
    commands.spawn((
        t(key, lang, 24.0),
        TextColor(color),
        UiTransform::default(),
        UiAnim {
            delay: 0.3,
            bob: if record.0 { 3.0 } else { 0.0 },
            ..default()
        },
        ChildOf(panel),
    ));
    let buttons = commands
        .spawn((
            Node {
                column_gap: px(14),
                margin: UiRect::top(px(10)),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    menu_button(
        &mut commands,
        buttons,
        t(Key::PlayAgain, lang, 24.0),
        MENU_GREEN,
        200.0,
        56.0,
    )
    .insert(UiAnim::pop(0.2))
    .observe(go_to(GameState::Playing));
    menu_button(
        &mut commands,
        buttons,
        t(Key::MainMenu, lang, 24.0),
        MENU_WOOD,
        200.0,
        56.0,
    )
    .insert(UiAnim::pop(0.27))
    .observe(go_to(GameState::Menu));
}
