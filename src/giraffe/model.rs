use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{
    Action, Giraffe, NIBBLE_LIFT, NIBBLE_REACH, SWING_ANGLE, SWING_DURATION, SWING_IMPACT,
    SWING_RANGE,
};
use crate::{
    config::FruitKind,
    economy::RumpRig,
    enemy::Fruit,
    tower_models::{joint, mesh},
};

pub const HEAD_OFFSET: Vec2 = Vec2::new(28.0, 48.0);
const NECK_BASE: Vec3 = Vec3::new(12.5, 9.0, 5.0);
const RESTING_HEAD: Vec3 = Vec3::new(HEAD_OFFSET.x, HEAD_OFFSET.y, 13.0);
const NEUTRAL_YAW: f32 = -0.47;
pub(super) const NIBBLE_MOUTH: Vec3 = Vec3::new(13.0, -4.0, 0.0);

#[derive(Resource)]
pub struct GiraffeAssets {
    sphere: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    tapered_neck: Handle<Mesh>,
    coat: Handle<StandardMaterial>,
    neck_coat: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    chestnut: Handle<StandardMaterial>,
    cream: Handle<StandardMaterial>,
    hoof: Handle<StandardMaterial>,
    eye: Handle<StandardMaterial>,
    catchlight: Handle<StandardMaterial>,
    ear: Handle<StandardMaterial>,
    tongue: Handle<StandardMaterial>,
    shadow: Handle<StandardMaterial>,
    food: [Handle<StandardMaterial>; 2],
}

impl GiraffeAssets {
    pub(super) fn snack(&self, kind: FruitKind) -> Handle<StandardMaterial> {
        self.food[usize::from(kind == FruitKind::Strawberry)].clone()
    }
}

#[derive(Component)]
pub(super) struct GiraffeModel {
    neck: Entity,
    head: Entity,
    jaw: Entity,
    eyes: [Entity; 2],
    tail: Entity,
    tongue: Entity,
}

pub(super) fn prepare_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let coat = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(coat_texture(9, 6))),
        perceptual_roughness: 0.78,
        ..default()
    });
    let neck_coat = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(coat_texture(4, 6))),
        perceptual_roughness: 0.78,
        ..default()
    });
    let shadow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.13, 0.16, 0.08, 0.25),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let food = [FruitKind::Grape, FruitKind::Strawberry].map(|kind| {
        materials.add(StandardMaterial {
            base_color: kind.stats().color,
            unlit: true,
            ..default()
        })
    });
    let mut solid = |r, g, b, roughness| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: roughness,
            ..default()
        })
    };
    commands.insert_resource(GiraffeAssets {
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(24, 16)),
        cylinder: meshes.add(Cylinder::new(1.0, 1.0)),
        tapered_neck: meshes.add(ConicalFrustum {
            radius_top: 3.7,
            radius_bottom: 7.1,
            height: 1.0,
        }),
        coat,
        neck_coat,
        food,
        gold: solid(0.96, 0.68, 0.33, 0.72),
        chestnut: solid(0.48, 0.25, 0.12, 0.72),
        cream: solid(1.0, 0.86, 0.61, 0.76),
        hoof: solid(0.29, 0.20, 0.15, 0.77),
        eye: solid(0.16, 0.10, 0.074, 0.41),
        catchlight: solid(0.98, 0.92, 0.78, 0.58),
        ear: solid(0.86, 0.49, 0.33, 0.82),
        tongue: solid(0.68, 0.29, 0.44, 0.55),
        shadow,
    });
}

/// Irregular, flat coat patches, with the grid wrapped at the UV seam.
fn coat_texture(columns: i32, rows: i32) -> Image {
    const SIZE: u32 = 128;
    let jitter = |x: i32, y: i32, salt: u32| {
        let mut n = (x.rem_euclid(columns) as u32).wrapping_mul(0x9E37_79B9)
            ^ (y as u32).wrapping_mul(0x85EB_CA6B)
            ^ salt;
        n ^= n >> 16;
        n = n.wrapping_mul(0x7FEB_352D);
        n ^= n >> 15;
        (n & 255) as f32 / 255.0
    };
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = (Vec2::new(x as f32, y as f32) + 0.5) / SIZE as f32
                * Vec2::new(columns as f32, rows as f32);
            let cell = p.floor().as_ivec2();
            let (mut closest, mut second) = (f32::INFINITY, f32::INFINITY);
            for cy in cell.y - 1..=cell.y + 1 {
                for cx in cell.x - 1..=cell.x + 1 {
                    let center = Vec2::new(
                        cx as f32 + 0.15 + 0.7 * jitter(cx, cy, 73),
                        cy as f32 + 0.15 + 0.7 * jitter(cx, cy, 391),
                    );
                    let d = p.distance_squared(center);
                    if d < closest {
                        second = closest;
                        closest = d;
                    } else {
                        second = second.min(d);
                    }
                }
            }
            let patch = ((second.sqrt() - closest.sqrt() - 0.15) * 16.0).clamp(0.0, 1.0);
            let base = [248.0, 189.0, 103.0];
            let spot = [164.0, 84.0, 38.0];
            pixels.extend((0..3).map(|i| (base[i] + (spot[i] - base[i]) * patch) as u8));
            pixels.push(255);
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub fn spawn_model(commands: &mut Commands, assets: &GiraffeAssets, parent: Entity) -> Entity {
    let root = joint(commands, parent, Transform::default());
    ball(
        commands,
        assets,
        root,
        &assets.shadow,
        [0.0, -16.0, -30.0],
        [24.0, 7.0, 0.5],
    );
    let rig = joint(commands, root, Transform::IDENTITY);
    let body = joint(
        commands,
        rig,
        Transform::from_rotation(Quat::from_rotation_y(NEUTRAL_YAW) * Quat::from_rotation_x(0.29)),
    );
    commands.entity(rig).insert(RumpRig::forward_x(
        parent,
        body,
        Vec3::new(13.5, -15.0, 0.0),
        Vec3::new(-20.0, 4.2, 0.0),
        0.36,
    ));
    ball(
        commands,
        assets,
        body,
        &assets.coat,
        [-1.0, 7.0, 0.0],
        [20.0, 9.4, 9.0],
    );
    ball(
        commands,
        assets,
        body,
        &assets.coat,
        [10.5, 7.5, 0.0],
        [10.2, 10.1, 8.6],
    );
    for (x, z, stride) in [
        (-13.0, -6.1, 1.4),
        (13.5, -6.1, 2.4),
        (-13.0, 6.1, -3.2),
        (13.5, 6.1, 0.0),
    ] {
        let foot_x = x + stride;
        let upper = ball(
            commands,
            assets,
            body,
            &assets.gold,
            [x, -1.0, z],
            [3.8, 8.0, 3.6],
        );
        commands
            .entity(upper)
            .entry::<Transform>()
            .and_modify(move |mut tf| tf.rotate_z(stride * 0.11));
        ball(
            commands,
            assets,
            body,
            &assets.gold,
            [foot_x, -9.0, z],
            [2.4, 7.0, 2.5],
        );
        ball(
            commands,
            assets,
            body,
            &assets.hoof,
            [foot_x + 0.6, -15.0, z],
            [3.0, 2.15, 2.9],
        );
    }
    let tail = joint(commands, body, Transform::from_xyz(-18.0, 7.5, -0.5));
    let tail_stem = ball(
        commands,
        assets,
        tail,
        &assets.gold,
        [-2.7, -5.3, 0.0],
        [1.35, 7.5, 1.4],
    );
    commands
        .entity(tail_stem)
        .entry::<Transform>()
        .and_modify(|mut tf| tf.rotate_z(-0.4));
    ball(
        commands,
        assets,
        tail,
        &assets.chestnut,
        [-5.0, -12.0, 0.0],
        [2.5, 3.0, 2.4],
    );

    let neck = mesh(
        commands,
        rig,
        &assets.tapered_neck,
        &assets.neck_coat,
        neck_pose(RESTING_HEAD),
    );
    let head = joint(
        commands,
        rig,
        Transform::from_translation(RESTING_HEAD).with_rotation(Quat::from_rotation_y(NEUTRAL_YAW)),
    );
    ball(
        commands,
        assets,
        head,
        &assets.gold,
        [0.0, 0.1, 0.0],
        [8.7, 6.2, 5.6],
    );
    ball(
        commands,
        assets,
        head,
        &assets.cream,
        [7.6, -2.4, 0.0],
        [7.5, 4.0, 4.8],
    );
    ball(
        commands,
        assets,
        head,
        &assets.gold,
        [4.5, 1.5, 0.0],
        [5.5, 3.8, 4.6],
    );
    let jaw = joint(commands, head, Transform::from_xyz(5.3, -4.3, 0.0));
    ball(
        commands,
        assets,
        jaw,
        &assets.cream,
        [2.4, -0.6, 0.0],
        [5.7, 2.45, 4.05],
    );
    let eyes = [-1.0, 1.0].map(|side| {
        let ear = joint(
            commands,
            head,
            Transform::from_xyz(-5.6, 3.4, side * 4.2)
                .with_rotation(Quat::from_rotation_y(side * 0.55)),
        );
        ball(
            commands,
            assets,
            ear,
            &assets.gold,
            [-3.6, 1.4, side * 1.8],
            [5.0, 2.8, 2.05],
        );
        ball(
            commands,
            assets,
            ear,
            &assets.ear,
            [-3.9, 2.6, side * 1.9],
            [3.7, 1.65, 1.6],
        );
        ball(
            commands,
            assets,
            head,
            &assets.gold,
            [-2.1, 7.2, side * 2.65],
            [1.25, 3.5, 1.25],
        );
        ball(
            commands,
            assets,
            head,
            &assets.chestnut,
            [-2.1, 10.3, side * 2.65],
            [1.85, 1.9, 1.85],
        );
        ball(
            commands,
            assets,
            head,
            &assets.hoof,
            [11.6, -1.8, side * 3.55],
            [0.9, 0.55, 0.54],
        );
        let eye = joint(commands, head, Transform::from_xyz(2.2, 1.7, side * 5.18));
        ball(
            commands,
            assets,
            eye,
            &assets.eye,
            [0.0, 0.0, 0.0],
            [1.86, 1.51, 0.86],
        );
        ball(
            commands,
            assets,
            eye,
            &assets.catchlight,
            [0.52, 0.44, side * 0.70],
            [0.52, 0.51, 0.35],
        );
        eye
    });

    let tongue = mesh(
        commands,
        rig,
        &assets.cylinder,
        &assets.tongue,
        Transform::default(),
    );
    commands.entity(tongue).insert(Visibility::Hidden);
    commands.entity(root).insert(GiraffeModel {
        neck,
        head,
        jaw,
        eyes,
        tail,
        tongue,
    });
    root
}

fn ball(
    commands: &mut Commands,
    assets: &GiraffeAssets,
    parent: Entity,
    material: &Handle<StandardMaterial>,
    position: [f32; 3],
    scale: [f32; 3],
) -> Entity {
    mesh(
        commands,
        parent,
        &assets.sphere,
        material,
        Transform::from_translation(Vec3::from_array(position)).with_scale(Vec3::from_array(scale)),
    )
}

fn neck_pose(head: Vec3) -> Transform {
    let offset = head - NECK_BASE;
    Transform::from_translation((head + NECK_BASE) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, offset.normalize()))
        .with_scale(Vec3::new(1.0, offset.length(), 1.0))
}

pub(super) fn nibble_pose(offset: Vec2, elapsed: f32) -> (Vec3, Quat) {
    let direction = offset.normalize_or_zero();
    let reach = (elapsed / NIBBLE_REACH).clamp(0.0, 1.0);
    let lift = ((elapsed - NIBBLE_REACH) / NIBBLE_LIFT).clamp(0.0, 1.0);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let rotation = Quat::from_rotation_y(NEUTRAL_YAW.lerp(
        -std::f32::consts::FRAC_PI_2 + direction.x * 1.12,
        smooth(reach),
    )) * Quat::from_rotation_z(-0.25 * reach + 0.42 * smooth(lift));
    let dipped = offset.extend(6.0) - rotation * NIBBLE_MOUTH;
    let raised = (RESTING_HEAD.truncate() + direction * 8.0).extend(23.0);
    (
        RESTING_HEAD
            .lerp(dipped, smooth(reach))
            .lerp(raised, smooth(lift)),
        rotation,
    )
}

pub(super) fn animate(
    time: Res<Time>,
    models: Query<(&GiraffeModel, &ChildOf)>,
    giraffes: Query<(&Giraffe, &Transform)>,
    fruits: Query<(&Transform, &Fruit)>,
    mut parts: Query<&mut Transform, (Without<Giraffe>, Without<Fruit>)>,
    mut visibility: Query<&mut Visibility>,
) {
    for (model, parent) in &models {
        let t = time.elapsed_secs() + parent.parent().index_u32() as f32 * 0.71;
        let mut head =
            RESTING_HEAD + Vec3::new((t * 1.6).sin() * 1.35, (t * 2.2).sin() * 0.65, 0.0);
        let mut pitch = (t * 1.35).sin() * 0.04;
        let mut yaw = NEUTRAL_YAW + (t * 1.7).sin() * 0.09;
        let mut tongue_tip = None;
        let mut nibble = None;
        let mut jaw_angle = 0.0;
        if let Ok((giraffe, transform)) = giraffes.get(parent.parent()) {
            let origin = transform.translation.truncate();
            let aim = match giraffe.action {
                Action::Idle => None,
                Action::Extend { target, tip } => {
                    if tip.distance(origin) > 24.0 {
                        tongue_tip = Some(tip - origin);
                    }
                    fruits
                        .get(target)
                        .ok()
                        .map(|(tf, _)| tf.translation.truncate())
                }
                Action::Pull { target, .. } => fruits.get(target).ok().map(|(tf, _)| {
                    let tip = tf.translation.truncate();
                    tongue_tip = Some(tip - origin);
                    tip
                }),
                Action::Swing {
                    direction, elapsed, ..
                } => {
                    let angle = if elapsed < SWING_IMPACT {
                        let f = elapsed / SWING_IMPACT;
                        -SWING_ANGLE * (1.0 - f.powi(3))
                    } else {
                        SWING_ANGLE * ((elapsed - SWING_IMPACT) * 11.0).sin().max(0.0)
                    };
                    let sweep = Vec2::from_angle(angle).rotate(direction);
                    let reach = (elapsed / SWING_IMPACT).clamp(0.0, 1.0)
                        * ((SWING_DURATION - elapsed) * 8.0).clamp(0.0, 1.0);
                    let follow_through =
                        (sweep * (SWING_RANGE * 0.60) + Vec2::Y * 16.0).extend(13.0);
                    head = head.lerp(follow_through, reach);
                    pitch += sweep.y * 0.46 * reach;
                    yaw = yaw.lerp(-std::f32::consts::FRAC_PI_2 + sweep.x * 1.12, reach);
                    None
                }
                Action::Nibble { target, elapsed } => {
                    if let Ok((tf, fruit)) = fruits.get(target) {
                        let anchor = fruit
                            .meal
                            .as_ref()
                            .map_or(tf.translation.truncate(), |meal| meal.anchor);
                        nibble = Some(nibble_pose(anchor - origin, elapsed));
                        jaw_angle = if elapsed < NIBBLE_REACH {
                            (elapsed / NIBBLE_REACH) * 0.45
                        } else {
                            0.10 + 0.32 * ((elapsed - NIBBLE_REACH) * 20.0).sin().max(0.0)
                        };
                    }
                    None
                }
            };
            if let Some(aim) = aim {
                let direction = (aim - origin).normalize_or_zero();
                head += Vec3::new(direction.x * 16.0, direction.y * 11.0 - 8.0, 0.0);
                pitch += direction.y * 0.31;
                yaw = -std::f32::consts::FRAC_PI_2 + direction.x * 1.12;
            }
        }

        let (head, rotation) = nibble.unwrap_or((
            head,
            Quat::from_rotation_z(pitch) * Quat::from_rotation_y(yaw),
        ));
        *parts.get_mut(model.neck).unwrap() = neck_pose(head);
        *parts.get_mut(model.head).unwrap() =
            Transform::from_translation(head).with_rotation(rotation);
        parts.get_mut(model.jaw).unwrap().rotation = Quat::from_rotation_z(-jaw_angle);
        parts.get_mut(model.tail).unwrap().rotation = Quat::from_rotation_z((t * 2.3).sin() * 0.18);
        let blink = ((t.rem_euclid(4.3) - 0.09).abs() * 18.0).clamp(0.12, 1.0);
        for eye in model.eyes {
            parts.get_mut(eye).unwrap().scale.y = blink;
        }

        let mut shown = visibility.get_mut(model.tongue).unwrap();
        if let Some(tip) = tongue_tip {
            let mouth = head + rotation * Vec3::new(13.0, -5.0, 0.0);
            let tip = tip.extend(7.0);
            let offset = tip - mouth;
            *parts.get_mut(model.tongue).unwrap() =
                Transform::from_translation((mouth + tip) * 0.5)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, offset.normalize()))
                    .with_scale(Vec3::new(1.65, offset.length(), 1.65));
            *shown = Visibility::Inherited;
        } else {
            *shown = Visibility::Hidden;
        }
    }
}
