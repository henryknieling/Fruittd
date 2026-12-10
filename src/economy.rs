use bevy::prelude::*;

use crate::GameState;

#[derive(Resource)]
pub struct Bank {
    pub money: u32,
    pub lives: u32,
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            money: 150,
            lives: 20,
        }
    }
}

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bank>()
            .add_systems(Update, check_game_over.run_if(in_state(GameState::Playing)));
    }
}

fn check_game_over(bank: Res<Bank>, mut next: ResMut<NextState<GameState>>) {
    if bank.lives == 0 {
        next.set(GameState::GameOver);
    }
}
