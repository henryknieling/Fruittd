//! Cameras and letterboxing: the game is always shown at 16:9, scaled to fit
//! the window, with dark bars filling the rest.

use bevy::camera::{ScalingMode, Viewport, visibility::RenderLayers};
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::window::PrimaryWindow;

use crate::{
    map::{HEIGHT, WIDTH},
    tower_models::WorldModelCamera,
};

const BAR_COLOR: Color = Color::srgb(0.118, 0.118, 0.118);

#[derive(Component)]
pub struct MainCamera;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_cameras)
            // Every frame: resizes and scale factor changes (e.g. moving the
            // window to another monitor) both affect the viewport.
            .add_systems(PostUpdate, fit_viewport.before(UiSystems::Prepare));
    }
}

fn spawn_cameras(mut commands: Commands) {
    // Only clears the whole window for the bars.
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(BAR_COLOR),
            ..default()
        },
        RenderLayers::none(),
    ));
    commands.spawn((
        Camera2d,
        MainCamera,
        IsDefaultUiCamera,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: WIDTH,
                height: HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn fit_viewport(
    window: Single<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Camera, Or<(With<MainCamera>, With<WorldModelCamera>)>>,
    mut ui_scale: ResMut<UiScale>,
) {
    let size = window.physical_size().as_vec2();
    if size.x < 1.0 || size.y < 1.0 {
        return;
    }
    let scale = (size.x / WIDTH).min(size.y / HEIGHT);
    let view = (Vec2::new(WIDTH, HEIGHT) * scale).round().max(Vec2::ONE);
    let viewport = Viewport {
        physical_position: ((size - view) / 2.0).as_uvec2(),
        physical_size: view.as_uvec2(),
        ..default()
    };
    for mut camera in &mut cameras {
        if camera.viewport.as_ref().is_none_or(|v| {
            v.physical_position != viewport.physical_position
                || v.physical_size != viewport.physical_size
        }) {
            camera.viewport = Some(viewport.clone());
        }
    }
    // UI is laid out in logical pixels of the viewport.
    let ui = scale / window.scale_factor();
    if ui_scale.0 != ui {
        ui_scale.0 = ui;
    }
}
