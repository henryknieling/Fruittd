use bevy::{
    camera::{ScalingMode, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
};

use crate::map::{HEIGHT, WIDTH};

pub const MODEL_LAYER: usize = 2;

#[derive(Component)]
pub struct WorldModelCamera;

pub fn setup_camera(mut commands: Commands) {
    // Both world cameras use the same orthographic XY coordinates.
    commands.spawn((
        Camera3d::default(),
        WorldModelCamera,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: WIDTH,
                height: HEIGHT,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0.0, 0.0, 250.0),
        RenderLayers::layer(MODEL_LAYER),
        Tonemapping::None,
        DebandDither::Disabled,
    ));
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.82),
            illuminance: 6200.0,
            ..default()
        },
        Transform::from_xyz(-80.0, 100.0, 130.0).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::layer(MODEL_LAYER),
    ));
}

pub fn joint(commands: &mut Commands, parent: Entity, transform: Transform) -> Entity {
    commands
        .spawn((transform, Visibility::Inherited, ChildOf(parent)))
        .id()
}

pub fn mesh(
    commands: &mut Commands,
    parent: Entity,
    geometry: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) -> Entity {
    commands
        .spawn((
            Mesh3d(geometry.clone()),
            MeshMaterial3d(material.clone()),
            transform,
            Visibility::Inherited,
            RenderLayers::layer(MODEL_LAYER),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}
