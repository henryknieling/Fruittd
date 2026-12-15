//! Full-body animals for the detail view. The bodies are drawn from flat
//! shapes with a darker outline (Kenney style), the head is the real sprite.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use crate::config::AnimalKind;

/// Render layer of the detail stage, invisible to the main camera.
pub const STAGE_LAYER: usize = 1;
const OUTLINE: f32 = 6.0;

#[derive(Clone, Copy)]
enum S {
    /// Half width, half height.
    E(f32, f32),
    /// Radius, length of the straight part (vertical).
    C(f32, f32),
}

/// Swinging part (tail, wing, arm).
#[derive(Component)]
pub struct Wag {
    base: f32,
    amp: f32,
    speed: f32,
}

/// Slight breathing of the torso.
#[derive(Component)]
pub struct Breathe;

#[derive(Component)]
pub struct HeadBob(f32);

pub fn animate_bodies(
    time: Res<Time<Real>>,
    mut wags: Query<(&Wag, &mut Transform), (Without<Breathe>, Without<HeadBob>)>,
    mut torsos: Query<&mut Transform, (With<Breathe>, Without<Wag>, Without<HeadBob>)>,
    mut heads: Query<(&HeadBob, &mut Transform), (Without<Wag>, Without<Breathe>)>,
) {
    let t = time.elapsed_secs();
    for (wag, mut tf) in &mut wags {
        tf.rotation = Quat::from_rotation_z(wag.base + (t * wag.speed).sin() * wag.amp);
    }
    let breath = (t * 2.0).sin();
    for mut tf in &mut torsos {
        tf.scale = Vec3::new(1.0 + breath * 0.012, 1.0 + breath * 0.025, 1.0);
    }
    for (bob, mut tf) in &mut heads {
        tf.translation.y = bob.0 + (t * 2.0 - 0.6).sin() * 3.0;
        tf.rotation = Quat::from_rotation_z((t * 0.9).sin() * 0.04);
    }
}

struct Painter<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<ColorMaterial>,
    root: Entity,
    z: f32,
}

impl Painter<'_, '_, '_> {
    fn mesh(&mut self, shape: S, grow: f32) -> Handle<Mesh> {
        match shape {
            S::E(w, h) => self.meshes.add(Ellipse::new(w + grow, h + grow)),
            S::C(r, len) => self.meshes.add(Capsule2d::new(r + grow, len)),
        }
    }

    /// Group of shapes around a pivot, sharing one outline color.
    fn part(
        &mut self,
        pivot: Vec2,
        rot: f32,
        line: Option<Color>,
        shapes: &[(S, Vec2, Color)],
    ) -> Entity {
        self.z += 0.01;
        let layer = RenderLayers::layer(STAGE_LAYER);
        let group = self
            .commands
            .spawn((
                Transform::from_translation(pivot.extend(self.z))
                    .with_rotation(Quat::from_rotation_z(rot)),
                Visibility::default(),
                ChildOf(self.root),
            ))
            .id();
        let mut layers = Vec::new();
        if let Some(line) = line {
            layers.push((OUTLINE, Some(line), 0.0));
        }
        layers.push((0.0, None, 0.004));
        for (grow, line, z) in layers {
            for (i, (shape, offset, fill)) in shapes.iter().enumerate() {
                let mesh = self.mesh(*shape, grow);
                let color = line.unwrap_or(*fill);
                let material = self.materials.add(color);
                self.commands.spawn((
                    Mesh2d(mesh),
                    MeshMaterial2d(material),
                    Transform::from_translation(offset.extend(z + i as f32 * 0.0001)),
                    layer.clone(),
                    ChildOf(group),
                ));
            }
        }
        group
    }

    fn wag(&mut self, e: Entity, base: f32, amp: f32, speed: f32) {
        self.commands.entity(e).insert(Wag { base, amp, speed });
    }

    fn shadow(&mut self, pos: Vec2, w: f32) {
        self.part(
            pos,
            0.0,
            None,
            &[(S::E(w, 14.0), Vec2::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.16))],
        );
    }
}

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::srgb(r, g, b)
}

/// Static background of the stage: sky, sun, clouds and hills.
pub fn spawn_backdrop(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    root: Entity,
) {
    let mut p = Painter {
        commands,
        meshes,
        materials,
        root,
        z: -5.0,
    };
    let sun = rgb(1.0, 0.92, 0.55);
    p.part(
        Vec2::new(140.0, 150.0),
        0.0,
        None,
        &[
            (S::E(58.0, 58.0), Vec2::ZERO, sun.with_alpha(0.35)),
            (S::E(40.0, 40.0), Vec2::ZERO, sun),
        ],
    );
    let cloud = Color::srgba(1.0, 1.0, 1.0, 0.9);
    for (pos, s) in [
        (Vec2::new(-130.0, 140.0), 1.0),
        (Vec2::new(60.0, 95.0), 0.7),
    ] {
        p.part(
            pos,
            0.0,
            None,
            &[
                (S::E(40.0 * s, 22.0 * s), Vec2::new(-30.0 * s, 0.0), cloud),
                (
                    S::E(34.0 * s, 28.0 * s),
                    Vec2::new(5.0 * s, 10.0 * s),
                    cloud,
                ),
                (
                    S::E(38.0 * s, 20.0 * s),
                    Vec2::new(36.0 * s, -2.0 * s),
                    cloud,
                ),
            ],
        );
    }
    p.part(
        Vec2::ZERO,
        0.0,
        None,
        &[
            (
                S::E(260.0, 120.0),
                Vec2::new(-170.0, -200.0),
                rgb(0.42, 0.68, 0.35),
            ),
            (
                S::E(260.0, 110.0),
                Vec2::new(190.0, -210.0),
                rgb(0.37, 0.63, 0.31),
            ),
            (
                S::E(330.0, 80.0),
                Vec2::new(0.0, -225.0),
                rgb(0.45, 0.72, 0.37),
            ),
        ],
    );
}

/// Spawns the full-body animal as children of `root`.
pub fn spawn_body(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    root: Entity,
    kind: AnimalKind,
    head: Handle<Image>,
) {
    let mut p = Painter {
        commands,
        meshes,
        materials,
        root,
        z: 0.0,
    };
    let v = Vec2::new;
    let (head_pos, head_height) = match kind {
        AnimalKind::Monkey => {
            let (b, l, o) = (
                rgb(0.63, 0.4, 0.22),
                rgb(0.75, 0.52, 0.35),
                rgb(0.38, 0.22, 0.11),
            );
            p.shadow(v(0.0, -188.0), 85.0);
            let tail = p.part(
                v(40.0, -130.0),
                -0.7,
                Some(o),
                &[
                    (S::C(8.0, 80.0), v(0.0, 48.0), b),
                    (S::E(15.0, 15.0), v(4.0, 94.0), b),
                ],
            );
            p.wag(tail, -0.7, 0.2, 2.5);
            p.part(
                Vec2::ZERO,
                0.0,
                Some(o),
                &[
                    (S::C(15.0, 40.0), v(-30.0, -150.0), b),
                    (S::C(15.0, 40.0), v(30.0, -150.0), b),
                    (S::E(22.0, 11.0), v(-36.0, -178.0), l),
                    (S::E(22.0, 11.0), v(36.0, -178.0), l),
                ],
            );
            let arm = &[
                (S::C(13.0, 56.0), v(0.0, -36.0), b),
                (S::E(15.0, 15.0), v(0.0, -76.0), l),
            ];
            let left = p.part(v(-48.0, -60.0), -0.35, Some(o), arm);
            p.wag(left, -0.35, 0.06, 1.5);
            let torso = p.part(
                v(0.0, -95.0),
                0.0,
                Some(o),
                &[
                    (S::E(58.0, 70.0), Vec2::ZERO, b),
                    (S::E(38.0, 48.0), v(0.0, -8.0), l),
                ],
            );
            p.commands.entity(torso).insert(Breathe);
            let right = p.part(v(48.0, -60.0), 2.5, Some(o), arm);
            p.wag(right, 2.5, 0.35, 4.0);
            (v(0.0, 20.0), 150.0)
        }
        AnimalKind::Hippo => {
            let (b, s, o) = (
                rgb(0.32, 0.55, 0.86),
                rgb(0.25, 0.47, 0.76),
                rgb(0.16, 0.33, 0.56),
            );
            p.shadow(v(0.0, -188.0), 150.0);
            p.part(
                Vec2::ZERO,
                0.0,
                Some(o),
                &[
                    (S::C(22.0, 24.0), v(-95.0, -155.0), s),
                    (S::C(22.0, 24.0), v(95.0, -155.0), s),
                ],
            );
            let tail = p.part(
                v(128.0, -80.0),
                -1.2,
                Some(o),
                &[
                    (S::C(6.0, 26.0), v(0.0, 18.0), b),
                    (S::E(9.0, 9.0), v(0.0, 36.0), o),
                ],
            );
            p.wag(tail, -1.2, 0.3, 3.5);
            let torso = p.part(
                v(0.0, -95.0),
                0.0,
                Some(o),
                &[
                    (S::E(140.0, 78.0), Vec2::ZERO, b),
                    (S::E(95.0, 34.0), v(0.0, -38.0), s),
                ],
            );
            p.commands.entity(torso).insert(Breathe);
            p.part(
                Vec2::ZERO,
                0.0,
                Some(o),
                &[
                    (S::C(24.0, 26.0), v(-50.0, -158.0), b),
                    (S::C(24.0, 26.0), v(50.0, -158.0), b),
                ],
            );
            (v(0.0, 5.0), 150.0)
        }
        AnimalKind::Giraffe => {
            let (b, sp, o, hoof) = (
                rgb(1.0, 0.8, 0.0),
                rgb(0.8, 0.64, 0.0),
                rgb(0.6, 0.48, 0.0),
                rgb(0.33, 0.2, 0.04),
            );
            p.shadow(v(0.0, -192.0), 110.0);
            p.part(
                Vec2::ZERO,
                0.0,
                Some(o),
                &[
                    (S::C(11.0, 80.0), v(-62.0, -140.0), sp),
                    (S::C(11.0, 80.0), v(62.0, -140.0), sp),
                    (S::E(13.0, 8.0), v(-62.0, -188.0), hoof),
                    (S::E(13.0, 8.0), v(62.0, -188.0), hoof),
                ],
            );
            let tail = p.part(
                v(88.0, -85.0),
                -0.9,
                Some(o),
                &[
                    (S::C(4.0, 40.0), v(0.0, 24.0), b),
                    (S::E(8.0, 11.0), v(0.0, 50.0), hoof),
                ],
            );
            p.wag(tail, -0.9, 0.25, 3.0);
            let torso = p.part(
                v(0.0, -90.0),
                0.0,
                Some(o),
                &[
                    (S::E(92.0, 52.0), Vec2::ZERO, b),
                    (S::E(14.0, 10.0), v(-40.0, 10.0), sp),
                    (S::E(12.0, 9.0), v(20.0, -18.0), sp),
                    (S::E(10.0, 8.0), v(55.0, 12.0), sp),
                    (S::E(11.0, 8.0), v(-10.0, 22.0), sp),
                    (S::E(9.0, 7.0), v(-60.0, -15.0), sp),
                ],
            );
            p.commands.entity(torso).insert(Breathe);
            p.part(
                Vec2::ZERO,
                0.0,
                Some(o),
                &[
                    (S::C(12.0, 80.0), v(-28.0, -140.0), b),
                    (S::C(12.0, 80.0), v(28.0, -140.0), b),
                    (S::E(14.0, 8.0), v(-28.0, -190.0), hoof),
                    (S::E(14.0, 8.0), v(28.0, -190.0), hoof),
                ],
            );
            let neck = p.part(
                v(0.0, -55.0),
                0.0,
                Some(o),
                &[
                    (S::C(24.0, 110.0), v(0.0, 60.0), b),
                    (S::E(9.0, 12.0), v(-8.0, 35.0), sp),
                    (S::E(8.0, 10.0), v(9.0, 75.0), sp),
                    (S::E(7.0, 9.0), v(-6.0, 110.0), sp),
                ],
            );
            p.wag(neck, 0.0, 0.03, 1.2);
            (v(0.0, 112.0), 125.0)
        }
        AnimalKind::Elephant => {
            let (b, s, o) = (
                rgb(0.82, 0.82, 0.82),
                rgb(0.74, 0.71, 0.71),
                rgb(0.45, 0.45, 0.45),
            );
            let nail = Color::WHITE;
            p.shadow(v(0.0, -188.0), 165.0);
            p.part(
                Vec2::ZERO,
                0.0,
                Some(o),
                &[
                    (S::C(26.0, 40.0), v(-100.0, -148.0), s),
                    (S::C(26.0, 40.0), v(100.0, -148.0), s),
                ],
            );
            let tail = p.part(
                v(140.0, -70.0),
                -1.1,
                Some(o),
                &[
                    (S::C(5.0, 36.0), v(0.0, 22.0), b),
                    (S::E(9.0, 12.0), v(0.0, 44.0), o),
                ],
            );
            p.wag(tail, -1.1, 0.3, 3.0);
            let torso = p.part(
                v(0.0, -85.0),
                0.0,
                Some(o),
                &[
                    (S::E(150.0, 88.0), Vec2::ZERO, b),
                    (S::E(110.0, 30.0), v(0.0, -52.0), s),
                ],
            );
            p.commands.entity(torso).insert(Breathe);
            p.part(
                Vec2::ZERO,
                0.0,
                Some(o),
                &[
                    (S::C(28.0, 40.0), v(-50.0, -150.0), b),
                    (S::C(28.0, 40.0), v(50.0, -150.0), b),
                ],
            );
            p.part(
                Vec2::ZERO,
                0.0,
                None,
                &[
                    (S::E(8.0, 6.0), v(-60.0, -183.0), nail),
                    (S::E(8.0, 6.0), v(-40.0, -183.0), nail),
                    (S::E(8.0, 6.0), v(40.0, -183.0), nail),
                    (S::E(8.0, 6.0), v(60.0, -183.0), nail),
                ],
            );
            (v(0.0, 15.0), 160.0)
        }
        AnimalKind::Snake => {
            let (b, l, o) = (
                rgb(0.4, 0.8, 0.2),
                rgb(0.47, 0.86, 0.28),
                rgb(0.2, 0.49, 0.06),
            );
            p.shadow(v(0.0, -190.0), 140.0);
            let tail = p.part(
                v(105.0, -168.0),
                -1.1,
                Some(o),
                &[(S::C(8.0, 60.0), v(0.0, 36.0), b)],
            );
            p.wag(tail, -1.1, 0.3, 3.0);
            for (y, w, h) in [
                (-160.0, 130.0, 34.0),
                (-118.0, 100.0, 30.0),
                (-80.0, 72.0, 26.0),
            ] {
                let coil = p.part(
                    v(0.0, y),
                    0.0,
                    Some(o),
                    &[
                        (S::E(w, h), Vec2::ZERO, b),
                        (S::E(w * 0.75, h * 0.28), v(0.0, -h * 0.4), l),
                    ],
                );
                p.commands.entity(coil).insert(Breathe);
            }
            let neck = p.part(
                v(0.0, -72.0),
                0.0,
                Some(o),
                &[
                    (S::C(28.0, 50.0), v(0.0, 32.0), b),
                    (S::E(14.0, 30.0), v(0.0, 26.0), l),
                ],
            );
            p.wag(neck, 0.0, 0.06, 1.6);
            (v(0.0, 40.0), 140.0)
        }
        AnimalKind::Parrot => {
            let (r, o) = (rgb(0.82, 0.19, 0.03), rgb(0.48, 0.12, 0.02));
            let (blue, yellow) = (rgb(0.36, 0.61, 0.95), rgb(1.0, 0.8, 0.0));
            let (wood, wood_o) = (rgb(0.55, 0.36, 0.18), rgb(0.33, 0.2, 0.08));
            let (leaf, leaf_o) = (rgb(0.4, 0.75, 0.3), rgb(0.2, 0.45, 0.15));
            p.shadow(v(0.0, -192.0), 120.0);
            for (rot, color) in [(0.28, blue), (-0.28, yellow), (0.0, r)] {
                let feather = p.part(
                    v(0.0, -115.0),
                    rot,
                    Some(o),
                    &[(S::C(11.0, 90.0), v(0.0, -55.0), color)],
                );
                p.wag(feather, rot, 0.08, 2.0);
            }
            p.part(
                v(0.0, -150.0),
                std::f32::consts::FRAC_PI_2,
                Some(wood_o),
                &[(S::C(13.0, 340.0), Vec2::ZERO, wood)],
            );
            p.part(
                v(-170.0, -135.0),
                0.5,
                Some(leaf_o),
                &[(S::E(24.0, 11.0), Vec2::ZERO, leaf)],
            );
            p.part(
                v(170.0, -165.0),
                -0.4,
                Some(leaf_o),
                &[(S::E(24.0, 11.0), Vec2::ZERO, leaf)],
            );
            let torso = p.part(
                v(0.0, -70.0),
                0.0,
                Some(o),
                &[(S::E(58.0, 75.0), Vec2::ZERO, r)],
            );
            p.commands.entity(torso).insert(Breathe);
            let grey = rgb(0.3, 0.3, 0.3);
            p.part(
                Vec2::ZERO,
                0.0,
                None,
                &[
                    (S::C(6.0, 14.0), v(-20.0, -140.0), grey),
                    (S::C(6.0, 14.0), v(20.0, -140.0), grey),
                ],
            );
            for side in [-1.0, 1.0] {
                let wing = p.part(
                    v(48.0 * side, -30.0),
                    0.25 * side,
                    Some(o),
                    &[
                        (S::E(26.0, 62.0), v(0.0, -45.0), blue),
                        (S::E(16.0, 24.0), v(0.0, -88.0), yellow),
                    ],
                );
                p.wag(wing, 0.25 * side, 0.1 * side, 5.0);
            }
            (v(0.0, 40.0), 135.0)
        }
    };

    p.z += 0.05;
    p.commands.spawn((
        Sprite {
            image: head,
            custom_size: Some(Vec2::new(head_height * kind.aspect(), head_height)),
            ..default()
        },
        Transform::from_translation(head_pos.extend(p.z)),
        HeadBob(head_pos.y),
        RenderLayers::layer(STAGE_LAYER),
        ChildOf(root),
    ));
}
