mod config;
mod economy;
mod enemy;
mod map;
mod projectile;
mod tower;
mod ui;
mod wave;

use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Playing,
    GameOver,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Fruittd".into(),
                resolution: (map::WIDTH as u32, map::HEIGHT as u32).into(),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.35, 0.6, 0.3)))
        .init_state::<GameState>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_plugins((
            map::MapPlugin,
            economy::EconomyPlugin,
            enemy::EnemyPlugin,
            tower::TowerPlugin,
            projectile::ProjectilePlugin,
            wave::WavePlugin,
            ui::UiPlugin,
        ))
        .run();
}
