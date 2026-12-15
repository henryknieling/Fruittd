//! Procedural fruit graphics in the style of the Kenney animal sprites:
//! flat colors, a darker outline and a simple face.

use bevy::color::Luminance;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use crate::config::FruitKind;

const ALL_FRUITS: [FruitKind; 6] = [
    FruitKind::Grape,
    FruitKind::Strawberry,
    FruitKind::Banana,
    FruitKind::Apple,
    FruitKind::Pineapple,
    FruitKind::Watermelon,
];

const EYE: Color = Color::srgb(0.17, 0.17, 0.17);
const LEAF: Color = Color::srgb(0.3, 0.65, 0.2);
const STEM: Color = Color::srgb(0.4, 0.25, 0.12);

struct Part {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
    transform: Transform,
}

/// Cached meshes and materials for every fruit kind.
#[derive(Resource)]
pub struct FruitArt {
    parts: HashMap<FruitKind, Vec<Part>>,
    carry_meshes: HashMap<FruitKind, Handle<Mesh>>,
}

impl FruitArt {
    /// Adds the fruit graphics as children of `parent`.
    pub fn attach(&self, commands: &mut Commands, parent: Entity, kind: FruitKind) {
        for part in &self.parts[&kind] {
            commands.spawn((
                Mesh2d(part.mesh.clone()),
                MeshMaterial2d(part.material.clone()),
                part.transform,
                ChildOf(parent),
            ));
        }
    }

    pub fn carry_mesh(&self, kind: FruitKind) -> Handle<Mesh> {
        self.carry_meshes[&kind].clone()
    }
}

pub struct FruitArtPlugin;

impl Plugin for FruitArtPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FruitArt>();
    }
}

impl FromWorld for FruitArt {
    fn from_world(world: &mut World) -> Self {
        world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
            let parts = ALL_FRUITS
                .into_iter()
                .map(|kind| (kind, fruit_parts(kind, &mut meshes, &mut materials)))
                .collect();
            let carry_meshes = ALL_FRUITS
                .into_iter()
                .map(|kind| (kind, meshes.add(Circle::new(kind.stats().radius))))
                .collect();
            FruitArt {
                parts,
                carry_meshes,
            }
        })
    }
}

fn fruit_parts(
    kind: FruitKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
) -> Vec<Part> {
    let s = kind.stats();
    let r = s.radius;
    let body = s.color;
    let outline = body.darker(0.22);
    let line = (r * 0.14).max(2.0);
    let mut parts = Vec::new();
    let mut z = 0.0;
    let mut add = |mesh: Mesh, color: Color, x: f32, y: f32, rot: f32| {
        z += 0.001;
        parts.push(Part {
            mesh: meshes.add(mesh),
            material: materials.add(color),
            transform: Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_z(rot)),
        });
    };

    // Things behind the body (crowns, stems).
    match kind {
        FruitKind::Pineapple => {
            for (x, rot) in [(-0.3, 0.45), (0.0, 0.0), (0.3, -0.45)] {
                add(
                    Ellipse::new(r * 0.2, r * 0.55).into(),
                    LEAF.darker(0.1),
                    x * r,
                    r * 1.05,
                    rot,
                );
            }
        }
        FruitKind::Apple | FruitKind::Grape => {
            add(
                Rectangle::new(r * 0.16, r * 0.5).into(),
                STEM,
                0.0,
                r * 1.0,
                -0.2,
            );
        }
        _ => {}
    }

    // Body with outline.
    let (w, h, rot) = match kind {
        FruitKind::Banana => (r * 1.3, r * 0.75, 0.35),
        FruitKind::Pineapple => (r * 0.9, r * 1.05, 0.0),
        _ => (r, r, 0.0),
    };
    add(
        Ellipse::new(w + line, h + line).into(),
        outline,
        0.0,
        0.0,
        rot,
    );
    add(Ellipse::new(w, h).into(), body, 0.0, 0.0, rot);

    // Surface details.
    match kind {
        FruitKind::Watermelon => {
            for x in [-0.55, 0.0, 0.55] {
                let half = (1.0_f32 - x * x).sqrt() * 0.92;
                add(
                    Ellipse::new(r * 0.11, r * half).into(),
                    body.lighter(0.12),
                    x * r,
                    0.0,
                    0.0,
                );
            }
        }
        FruitKind::Strawberry => {
            for (x, y) in [(-0.45, -0.1), (0.45, -0.15), (-0.2, -0.55), (0.25, -0.6)] {
                add(
                    Circle::new(r * 0.08).into(),
                    Color::srgb(1.0, 0.85, 0.4),
                    x * r,
                    y * r,
                    0.0,
                );
            }
        }
        FruitKind::Pineapple => {
            for (x, y) in [(-0.45, -0.45), (0.45, -0.45), (0.0, -0.75)] {
                add(
                    Circle::new(r * 0.1).into(),
                    body.darker(0.15),
                    x * r,
                    y * r,
                    0.0,
                );
            }
        }
        FruitKind::Banana => {
            let tip = Vec2::from_angle(0.35) * r * 1.25;
            add(Circle::new(r * 0.14).into(), STEM, tip.x, tip.y, 0.0);
        }
        _ => {}
    }

    // Shine.
    add(
        Ellipse::new(r * 0.22, r * 0.14).into(),
        Color::srgba(1.0, 1.0, 1.0, 0.35),
        -r * 0.45,
        r * 0.45,
        0.6,
    );

    // Leaves on top of the body.
    match kind {
        FruitKind::Strawberry => {
            for (x, rot) in [(-0.35, 0.9), (0.0, 0.0), (0.35, -0.9)] {
                add(
                    Ellipse::new(r * 0.18, r * 0.4).into(),
                    LEAF,
                    x * r,
                    r * 0.85,
                    rot,
                );
            }
        }
        FruitKind::Apple => {
            add(
                Ellipse::new(r * 0.3, r * 0.15).into(),
                LEAF,
                r * 0.28,
                r * 1.05,
                0.4,
            );
        }
        _ => {}
    }

    // Face.
    let eye = Ellipse::new(r * 0.12, r * 0.18);
    for x in [-0.32, 0.32] {
        add(eye.into(), EYE, x * r, r * 0.08, 0.0);
    }
    add(
        Ellipse::new(r * 0.2, r * 0.07).into(),
        EYE,
        0.0,
        -r * 0.32,
        0.0,
    );
    parts
}
