use bevy::prelude::*;

use crate::{GameState, config::AnimalKind, economy::Bank, tower::Selected, wave::Waves};

#[derive(Component)]
struct Hud;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud)
            .add_systems(Update, update_hud)
            .add_systems(OnEnter(GameState::GameOver), show_game_over);
    }
}

fn setup_hud(mut commands: Commands) {
    commands.spawn((
        Hud,
        Text::new(""),
        TextFont::from_font_size(18.0),
        Node {
            position_type: PositionType::Absolute,
            top: px(8),
            left: px(8),
            ..default()
        },
    ));
}

fn update_hud(
    bank: Res<Bank>,
    waves: Res<Waves>,
    selected: Res<Selected>,
    mut hud: Single<&mut Text, With<Hud>>,
) {
    let shop: Vec<String> = AnimalKind::ALL
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let s = a.stats();
            let mark = if *a == selected.0 { ">" } else { " " };
            format!("{mark}[{}] {} ({}$)", i + 1, s.name, s.cost)
        })
        .collect();
    hud.0 = format!(
        "Geld: {}$   Leben: {}   Welle: {}\n{}",
        bank.money,
        bank.lives,
        waves.number,
        shop.join("  ")
    );
}

fn show_game_over(mut commands: Commands, waves: Res<Waves>) {
    commands.spawn((
        Text::new(format!(
            "GAME OVER\nDu hast {} Wellen überlebt",
            waves.number
        )),
        TextFont::from_font_size(48.0),
        TextLayout::justify(Justify::Center),
        Node {
            position_type: PositionType::Absolute,
            top: percent(40),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
    ));
}
