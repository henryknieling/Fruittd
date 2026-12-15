// Bevy systems typically have many parameters and complex query types.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod config;
mod economy;
mod elephant;
mod enemy;
mod giraffe;
mod hippo;
mod map;
mod monkey;
mod parrot;
mod projectile;
mod snake;
mod tower;
mod tower_models;
mod ui;
mod wave;

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

/// Marks everything that is removed when a new game starts.
#[derive(Component, Default)]
pub struct GameEntity;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Fruittd".into(),
                        resolution: (map::WIDTH as u32, map::HEIGHT as u32).into(),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                // Web servers like `trunk serve` answer missing `.meta` files with
                // index.html, which breaks asset loading. We don't use meta files.
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .insert_resource(ClearColor(Color::srgb(0.35, 0.6, 0.3)))
        .init_state::<GameState>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(Startup, tower_models::setup_camera)
        .add_systems(OnEnter(GameState::Playing), clear_game)
        .add_plugins((
            map::MapPlugin,
            economy::EconomyPlugin,
            enemy::EnemyPlugin,
            elephant::ElephantPlugin,
            giraffe::GiraffePlugin,
            hippo::HippoPlugin,
            monkey::MonkeyPlugin,
            parrot::ParrotPlugin,
            snake::SnakePlugin,
            tower::TowerPlugin,
            projectile::ProjectilePlugin,
            wave::WavePlugin,
            ui::UiPlugin,
        ))
        .run();
}

fn clear_game(mut commands: Commands, entities: Query<Entity, With<GameEntity>>) {
    for e in &entities {
        commands.entity(e).despawn();
    }
}
