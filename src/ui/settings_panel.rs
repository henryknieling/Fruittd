//! Settings dialog, shared by the main menu and the pause menu.

use bevy::picking::events::{PointerClick, PointerPress};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::{
    GOLD, MENU_GREEN, MENU_WOOD, TEXT_SHADOW, UiButton, menu_button, set_text, spawn_modal,
};
use crate::i18n::{Key, Lang, t};
use crate::settings::Settings;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Channel {
    Master,
    Music,
    Sfx,
    Ui,
}

impl Channel {
    fn value(self, s: &mut Settings) -> &mut f32 {
        match self {
            Channel::Master => &mut s.master,
            Channel::Music => &mut s.music,
            Channel::Sfx => &mut s.sfx,
            Channel::Ui => &mut s.ui,
        }
    }
}

/// The open settings dialog (the dimmed backdrop).
#[derive(Component)]
pub struct SettingsPanel;

#[derive(Component)]
struct Slider(Channel);

#[derive(Component)]
struct SliderFill(Channel);

#[derive(Component)]
struct SliderKnob(Channel);

#[derive(Component)]
struct SliderValue(Channel);

#[derive(Component)]
struct FullscreenButton;

#[derive(Component)]
struct LangButton(Lang);

/// Slider that is currently dragged.
#[derive(Resource, Default)]
struct Dragging(Option<Entity>);

const SELECTED: Color = MENU_GREEN;
const UNSELECTED: Color = Color::srgb(0.32, 0.26, 0.2);

pub struct SettingsPanelPlugin;

impl Plugin for SettingsPanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dragging>()
            .add_systems(Update, (drag_sliders, sync_widgets, close_with_escape));
    }
}

/// Opens the settings dialog. `root` is added to the backdrop
/// (e.g. `DespawnOnExit(state)`).
pub fn open_settings(commands: &mut Commands, settings: &Settings, root: impl Bundle) {
    let lang = settings.lang;
    let panel = spawn_modal(commands, (SettingsPanel, root, GlobalZIndex(50)), 520.0);
    commands.spawn((
        t(Key::Settings, lang, 44.0),
        TextColor(GOLD),
        TEXT_SHADOW,
        ChildOf(panel),
    ));

    section(commands, panel, Key::Audio, lang);
    for (channel, key) in [
        (Channel::Master, Key::Master),
        (Channel::Music, Key::Music),
        (Channel::Sfx, Key::Sfx),
        (Channel::Ui, Key::UiSounds),
    ] {
        slider_row(commands, panel, channel, key, lang);
    }
    commands.spawn((
        t(Key::AudioHint, lang, 15.0),
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.55)),
        ChildOf(panel),
    ));

    section(commands, panel, Key::Display, lang);
    let row = labeled_row(commands, panel, Key::Fullscreen, lang);
    menu_button(
        commands,
        row,
        t(Key::Off, lang, 20.0),
        UNSELECTED,
        120.0,
        40.0,
    )
    .insert(FullscreenButton)
    .observe(|click: On<PointerClick>, mut settings: ResMut<Settings>| {
        if click.button == PointerButton::Primary {
            settings.fullscreen = !settings.fullscreen;
        }
    });

    section(commands, panel, Key::Language, lang);
    let row = commands
        .spawn((
            Node {
                column_gap: px(10),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    for (l, label) in [(Lang::De, "Deutsch"), (Lang::En, "English")] {
        menu_button(
            commands,
            row,
            super::text(label, 20.0),
            UNSELECTED,
            150.0,
            42.0,
        )
        .insert(LangButton(l))
        .observe(
            move |click: On<PointerClick>, mut settings: ResMut<Settings>| {
                if click.button == PointerButton::Primary && settings.lang != l {
                    settings.lang = l;
                }
            },
        );
    }

    commands.spawn((
        Node {
            height: px(6),
            ..default()
        },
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
         panels: Query<Entity, With<SettingsPanel>>| {
            if click.button == PointerButton::Primary {
                for e in &panels {
                    commands.entity(e).despawn();
                }
            }
        },
    );
}

fn section(commands: &mut Commands, panel: Entity, key: Key, lang: Lang) {
    commands.spawn((
        t(key, lang, 22.0),
        TextColor(GOLD),
        Node {
            align_self: AlignSelf::Start,
            margin: UiRect::top(px(6)),
            ..default()
        },
        ChildOf(panel),
    ));
}

fn labeled_row(commands: &mut Commands, panel: Entity, key: Key, lang: Lang) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px(16),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    commands.spawn((
        t(key, lang, 20.0),
        Node {
            width: px(130),
            ..default()
        },
        ChildOf(row),
    ));
    row
}

fn slider_row(commands: &mut Commands, panel: Entity, channel: Channel, key: Key, lang: Lang) {
    let row = labeled_row(commands, panel, key, lang);
    // Tall invisible hit area around the thin track, easier to grab.
    let track = commands
        .spawn((
            Slider(channel),
            RelativeCursorPosition::default(),
            Node {
                width: px(240),
                height: px(28),
                align_items: AlignItems::Center,
                ..default()
            },
            ChildOf(row),
        ))
        .observe(|press: On<PointerPress>, mut dragging: ResMut<Dragging>| {
            if press.button == PointerButton::Primary {
                dragging.0 = Some(press.entity);
            }
        })
        .id();
    let bar = commands
        .spawn((
            Node {
                width: percent(100),
                height: px(12),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.08, 0.06, 0.04)),
            ChildOf(track),
        ))
        .id();
    commands.spawn((
        SliderFill(channel),
        Node {
            width: percent(50),
            height: percent(100),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(MENU_GREEN),
        ChildOf(bar),
    ));
    commands.spawn((
        SliderKnob(channel),
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            width: px(24),
            height: px(24),
            margin: UiRect::left(px(-12)),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgb(0.98, 0.95, 0.88)),
        BorderColor::all(MENU_GREEN.darker(0.15)),
        ChildOf(track),
    ));
    commands.spawn((
        SliderValue(channel),
        super::text("", 20.0),
        Node {
            width: px(56),
            justify_content: JustifyContent::End,
            ..default()
        },
        ChildOf(row),
    ));
}

fn drag_sliders(
    mouse: Res<ButtonInput<MouseButton>>,
    mut dragging: ResMut<Dragging>,
    sliders: Query<(&Slider, &RelativeCursorPosition)>,
    mut settings: ResMut<Settings>,
) {
    let Some(entity) = dragging.0 else {
        return;
    };
    let Ok((slider, cursor)) = sliders.get(entity) else {
        dragging.0 = None;
        return;
    };
    if let Some(pos) = cursor.normalized {
        // Snap to whole percent.
        let value = ((pos.x + 0.5).clamp(0.0, 1.0) * 100.0).round() / 100.0;
        let current = *slider.0.value(settings.bypass_change_detection());
        if current != value {
            *slider.0.value(&mut settings) = value;
        }
    }
    if !mouse.pressed(MouseButton::Left) {
        dragging.0 = None;
    }
}

fn sync_widgets(
    settings: Res<Settings>,
    mut fills: Query<(&SliderFill, &mut Node), Without<SliderKnob>>,
    mut knobs: Query<(&SliderKnob, &mut Node), Without<SliderFill>>,
    mut values: Query<(&SliderValue, &mut Text)>,
    mut fullscreen: Query<(&mut UiButton, &Children), With<FullscreenButton>>,
    mut texts: Query<&mut crate::i18n::Tr>,
    mut langs: Query<(&LangButton, &mut UiButton), Without<FullscreenButton>>,
    added: Query<(), Added<SettingsPanel>>,
) {
    if !settings.is_changed() && added.is_empty() {
        return;
    }
    let mut s = settings.clone();
    for (fill, mut node) in &mut fills {
        node.width = percent(*fill.0.value(&mut s) * 100.0);
    }
    for (knob, mut node) in &mut knobs {
        node.left = percent(*knob.0.value(&mut s) * 100.0);
    }
    for (value, mut text) in &mut values {
        set_text(&mut text, format!("{:.0}%", *value.0.value(&mut s) * 100.0));
    }
    for (mut button, children) in &mut fullscreen {
        button.base = if s.fullscreen { SELECTED } else { UNSELECTED };
        for child in children.iter() {
            if let Ok(mut tr_key) = texts.get_mut(child) {
                let key = if s.fullscreen { Key::On } else { Key::Off };
                if tr_key.0 != key {
                    tr_key.0 = key;
                }
            }
        }
    }
    for (lang, mut button) in &mut langs {
        button.base = if lang.0 == s.lang {
            SELECTED
        } else {
            UNSELECTED
        };
    }
}

fn close_with_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    panels: Query<Entity, With<SettingsPanel>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        for e in &panels {
            commands.entity(e).despawn();
        }
    }
}
