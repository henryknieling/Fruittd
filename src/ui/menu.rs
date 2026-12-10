use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use super::{BUTTON_BG, GOLD, spawn_button, text};
use crate::{GameState, wave::Waves};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), show_menu)
            .add_systems(OnEnter(GameState::GameOver), show_game_over);
    }
}

/// Translucent full-screen overlay, blocks clicks on the playing field.
fn overlay(commands: &mut Commands, state: GameState) -> Entity {
    commands
        .spawn((
            DespawnOnExit(state),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(20),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
            GlobalZIndex(10),
        ))
        .id()
}

fn go_to(state: GameState) -> impl Fn(On<PointerClick>, ResMut<NextState<GameState>>) {
    move |click, mut next| {
        if click.button == PointerButton::Primary {
            next.set(state);
        }
    }
}

fn show_menu(mut commands: Commands) {
    let root = overlay(&mut commands, GameState::Menu);
    commands.spawn((text("Fruittd", 96.0), TextColor(GOLD), ChildOf(root)));
    commands.spawn((
        text("Die Tiere verteidigen ihr Zuhause gegen die Früchte!", 24.0),
        ChildOf(root),
    ));
    spawn_button(&mut commands, root, text("Spiel starten", 32.0), BUTTON_BG)
        .observe(go_to(GameState::Playing));
}

fn show_game_over(mut commands: Commands, waves: Res<Waves>) {
    let root = overlay(&mut commands, GameState::GameOver);
    commands.spawn((
        text("Game Over", 80.0),
        TextColor(Color::srgb(1.0, 0.3, 0.3)),
        ChildOf(root),
    ));
    let survived = waves.number.saturating_sub(1);
    commands.spawn((
        text(format!("Du hast {survived} Wellen überlebt."), 28.0),
        ChildOf(root),
    ));
    let buttons = commands
        .spawn((
            Node {
                column_gap: px(16),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    spawn_button(
        &mut commands,
        buttons,
        text("Nochmal spielen", 26.0),
        BUTTON_BG,
    )
    .observe(go_to(GameState::Playing));
    spawn_button(
        &mut commands,
        buttons,
        text("Hauptmenü", 26.0),
        Color::srgb(0.35, 0.35, 0.4),
    )
    .observe(go_to(GameState::Menu));
}
