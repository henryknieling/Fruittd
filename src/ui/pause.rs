//! Pause menu (Esc or P during a game).

use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx};

use super::fade::Transition;
use super::settings_panel::{SettingsPanel, open_settings};
use super::{GOLD, MENU_GREEN, MENU_RED, MENU_WOOD, TEXT_SHADOW, UiAnim, menu_button, spawn_modal};
use crate::GameState;
use crate::i18n::{Key, t};
use crate::settings::Settings;
use crate::tower::{Placing, SelectedTower};

#[derive(Component)]
struct PauseMenu;

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            toggle_pause
                .before(crate::tower::select_with_keys)
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(OnExit(GameState::Playing), resume_time);
    }
}

fn resume_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut time: ResMut<Time<Virtual>>,
    settings: Res<Settings>,
    placing: Res<Placing>,
    selected: Res<SelectedTower>,
    menus: Query<Entity, With<PauseMenu>>,
    panels: Query<(), With<SettingsPanel>>,
    mut sfx: MessageWriter<PlaySfx>,
) {
    let esc = keys.just_pressed(KeyCode::Escape);
    if !(esc || keys.just_pressed(KeyCode::KeyP)) || !panels.is_empty() {
        return;
    }
    if let Some(menu) = menus.iter().next() {
        commands.entity(menu).despawn();
        time.unpause();
        sfx.write(PlaySfx(Sfx::Close));
    } else if !esc || (placing.0.is_none() && selected.0.is_none()) {
        // Esc first cancels building or the selection.
        time.pause();
        open_pause_menu(&mut commands, &settings);
        sfx.write(PlaySfx(Sfx::Open));
    }
}

fn open_pause_menu(commands: &mut Commands, settings: &Settings) {
    let lang = settings.lang;
    let panel = spawn_modal(
        commands,
        (
            PauseMenu,
            DespawnOnExit(GameState::Playing),
            GlobalZIndex(40),
        ),
        360.0,
    );
    commands.spawn((
        t(Key::Paused, lang, 52.0),
        TextColor(GOLD),
        TEXT_SHADOW,
        ChildOf(panel),
    ));
    let buttons = [
        (Key::Resume, MENU_GREEN, Action::Resume),
        (Key::Settings, MENU_WOOD, Action::Settings),
        (Key::MainMenu, MENU_RED, Action::MainMenu),
    ];
    for (i, (key, color, action)) in buttons.into_iter().enumerate() {
        menu_button(commands, panel, t(key, lang, 26.0), color, 260.0, 56.0)
            .insert(UiAnim::pop(0.05 + i as f32 * 0.05))
            .observe(
                move |click: On<PointerClick>,
                      mut commands: Commands,
                      mut time: ResMut<Time<Virtual>>,
                      mut transition: ResMut<Transition>,
                      settings: Res<Settings>,
                      menus: Query<Entity, With<PauseMenu>>| {
                    if click.button != PointerButton::Primary {
                        return;
                    }
                    match action {
                        Action::Resume => {
                            for e in &menus {
                                commands.entity(e).despawn();
                            }
                            time.unpause();
                        }
                        Action::Settings => open_settings(
                            &mut commands,
                            &settings,
                            DespawnOnExit(GameState::Playing),
                        ),
                        Action::MainMenu => transition.go(GameState::Menu),
                    }
                },
            );
    }
}

#[derive(Clone, Copy)]
enum Action {
    Resume,
    Settings,
    MainMenu,
}
