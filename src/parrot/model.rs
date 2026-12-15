use bevy::prelude::*;

use super::{
    Action, LAND_TIME, NEST_PERCH, PECK_IMPACT, PECK_TIME, Parrot, RECOVERY, SWING_TIME, WINDUP,
    ease, nest_food_position, nest_food_scale,
};
use crate::{
    GameState,
    config::FruitKind,
    economy::RumpRig,
    enemy::Fruit,
    tower_models::{joint, mesh},
};

const TILT: f32 = 0.67;
const HEAD_ORIGIN: Vec3 = Vec3::new(0.0, 3.6, 11.0);
const BILL_TIP: Vec3 = Vec3::new(0.0, -2.0, 15.1);
const FOOT_CONTACT: Vec3 = Vec3::new(0.0, -8.7, -2.5);
const RIM_HEIGHT: f32 = 14.8;

#[derive(Resource)]
pub struct ParrotAssets {
    sphere: Handle<Mesh>,
    stick: Handle<Mesh>,
    red: Handle<StandardMaterial>,
    scarlet: Handle<StandardMaterial>,
    ruby: Handle<StandardMaterial>,
    yellow: Handle<StandardMaterial>,
    teal: Handle<StandardMaterial>,
    blue: Handle<StandardMaterial>,
    cream: Handle<StandardMaterial>,
    horn: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    straw: Handle<StandardMaterial>,
    shadow: Handle<StandardMaterial>,
    grape_shape: Handle<Mesh>,
    strawberry_shape: Handle<Mesh>,
    grape: Handle<StandardMaterial>,
    strawberry: Handle<StandardMaterial>,
}

impl ParrotAssets {
    pub(super) fn food(&self, kind: FruitKind) -> (Handle<Mesh>, Handle<StandardMaterial>) {
        match kind {
            FruitKind::Strawberry => (self.strawberry_shape.clone(), self.strawberry.clone()),
            _ => (self.grape_shape.clone(), self.grape.clone()),
        }
    }
}

#[derive(Component)]
pub(super) struct ParrotModel {
    body: Entity,
    head: Entity,
    jaw: Entity,
    wings: [Entity; 2],
    tips: [Entity; 2],
    feet: [Entity; 2],
    tail: Entity,
    shadow: Entity,
}

pub(super) fn prepare_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shadow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.085, 0.10, 0.042, 0.27),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let mut food = |color| {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.36,
            ..default()
        })
    };
    let grape = food(Color::srgb(0.64, 0.26, 0.78));
    let strawberry = food(Color::srgb(0.96, 0.21, 0.30));
    let mut surface = |r, g, b| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: 0.73,
            ..default()
        })
    };
    commands.insert_resource(ParrotAssets {
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(20, 12)),
        stick: meshes.add(Cylinder::new(1.0, 1.0)),
        red: surface(0.82, 0.12, 0.18),
        scarlet: surface(0.98, 0.29, 0.22),
        ruby: surface(0.59, 0.07, 0.17),
        yellow: surface(1.0, 0.67, 0.15),
        teal: surface(0.12, 0.66, 0.64),
        blue: surface(0.15, 0.36, 0.76),
        cream: surface(1.0, 0.92, 0.74),
        horn: surface(0.91, 0.69, 0.34),
        dark: surface(0.17, 0.12, 0.16),
        wood: surface(0.49, 0.27, 0.13),
        straw: surface(0.77, 0.54, 0.26),
        shadow,
        grape_shape: meshes.add(
            Sphere::new(FruitKind::Grape.stats().radius)
                .mesh()
                .uv(24, 16),
        ),
        strawberry_shape: meshes.add(
            Sphere::new(FruitKind::Strawberry.stats().radius)
                .mesh()
                .uv(24, 16),
        ),
        grape,
        strawberry,
    });
}

pub fn spawn_model(commands: &mut Commands, assets: &ParrotAssets, tower: Entity) -> Entity {
    let root = joint(commands, tower, Transform::IDENTITY);
    let ball = |commands: &mut Commands, parent, material, center: [f32; 3], scale: [f32; 3]| {
        mesh(
            commands,
            parent,
            &assets.sphere,
            material,
            Transform::from_translation(center.into()).with_scale(scale.into()),
        )
    };

    // The bowl's center is low enough to keep the stored fruit visible above the rim.
    ball(
        commands,
        root,
        &assets.shadow,
        [1.0, -5.0, 1.1],
        [27.0, 19.0, 0.3],
    );
    ball(
        commands,
        root,
        &assets.wood,
        [0.0, 0.0, 5.0],
        [24.0, 19.0, 5.8],
    );
    ball(
        commands,
        root,
        &assets.straw,
        [0.0, 1.4, 8.5],
        [19.9, 15.1, 2.8],
    );
    ball(
        commands,
        root,
        &assets.wood,
        [0.0, 2.7, 10.1],
        [15.0, 11.6, 1.65],
    );
    for (row, (rx, ry, z)) in [(22.0, 16.7, 8.8), (24.0, 18.4, 11.3), (22.8, 17.1, 13.5)]
        .into_iter()
        .enumerate()
    {
        for i in 0..15 {
            let a = (i as f32 + row as f32 * 0.47) * std::f32::consts::TAU / 15.0;
            let b = a + 0.51;
            let start = Vec3::new(a.cos() * rx, a.sin() * ry, z + a.sin() * 0.9);
            let end = Vec3::new(b.cos() * rx, b.sin() * ry, z - b.sin() * 0.9);
            let branch = if (i + row) % 3 == 0 {
                &assets.wood
            } else {
                &assets.straw
            };
            twig(commands, assets, root, branch, start, end, 1.95);
        }
    }
    for (a, b) in [
        ([-22.0, -5.0, 9.0], [-32.0, -11.0, 11.0]),
        ([-12.0, 14.0, 11.5], [-17.0, 23.0, 12.0]),
        ([17.0, 11.0, 10.0], [26.0, 16.0, 12.0]),
        ([20.0, -9.0, 9.0], [30.0, -10.0, 10.0]),
        ([10.0, -17.0, 11.0], [14.0, -22.0, 11.0]),
        ([-9.0, -9.0, 11.0], [-5.0, 10.0, 11.6]),
        ([6.0, -10.0, 11.0], [11.0, 8.0, 11.4]),
    ] {
        twig(
            commands,
            assets,
            root,
            &assets.straw,
            a.into(),
            b.into(),
            1.25,
        );
    }

    let parrot = Parrot::default();
    let shadow = ball(
        commands,
        root,
        &assets.shadow,
        [parrot.position.x + 5.0, parrot.position.y - 7.0, 2.0],
        [17.0, 8.0, 0.28],
    );
    let rig = joint(commands, root, Transform::IDENTITY);
    let body = joint(commands, rig, bird_pose(&parrot, 0.0));
    commands.entity(rig).insert(RumpRig::forward_z(
        tower,
        body,
        FOOT_CONTACT,
        Vec3::new(0.0, -2.8, -15.5),
        0.51,
    ));
    ball(
        commands,
        body,
        &assets.red,
        [0.0, -0.5, 0.0],
        [9.6, 9.3, 16.2],
    );
    ball(
        commands,
        body,
        &assets.scarlet,
        [0.0, -3.2, 6.7],
        [8.8, 7.9, 10.2],
    );
    ball(
        commands,
        body,
        &assets.ruby,
        [0.0, 3.8, -5.1],
        [8.8, 5.5, 10.7],
    );

    let head = joint(commands, body, Transform::from_translation(HEAD_ORIGIN));
    ball(
        commands,
        head,
        &assets.red,
        [0.0, 0.8, 0.8],
        [9.2, 9.8, 9.6],
    );
    ball(
        commands,
        head,
        &assets.scarlet,
        [0.0, 6.5, 2.0],
        [7.6, 4.5, 7.2],
    );
    ball(
        commands,
        head,
        &assets.horn,
        [0.0, 0.9, 9.7],
        [4.6, 4.9, 5.7],
    );
    ball(
        commands,
        head,
        &assets.horn,
        [0.0, -1.8, 13.1],
        [3.65, 4.5, 2.6],
    );
    let jaw = joint(commands, head, Transform::from_xyz(0.0, -3.1, 7.1));
    ball(
        commands,
        jaw,
        &assets.dark,
        [0.0, -0.3, 2.2],
        [3.6, 2.2, 4.4],
    );
    let mut feet = [Entity::PLACEHOLDER; 2];
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        ball(
            commands,
            head,
            &assets.cream,
            [side * 6.35, 0.6, 3.8],
            [3.05, 5.0, 5.0],
        );
        ball(
            commands,
            head,
            &assets.dark,
            [side * 8.55, 2.45, 5.05],
            [1.55, 2.5, 2.6],
        );
        ball(
            commands,
            head,
            &assets.cream,
            [side * 9.45, 3.2, 6.0],
            [0.78, 0.85, 0.8],
        );
        let toe = joint(commands, body, Transform::from_xyz(side * 5.0, -7.5, -4.4));
        feet[i] = toe;
        ball(
            commands,
            toe,
            &assets.horn,
            [0.0, 0.0, 0.0],
            [2.4, 2.05, 3.5],
        );
        for offset in [-1.2, 1.2] {
            ball(
                commands,
                toe,
                &assets.horn,
                [offset, -0.5, 2.4],
                [0.9, 0.95, 2.5],
            );
            ball(
                commands,
                toe,
                &assets.dark,
                [offset, -1.35, 4.1],
                [0.8, 0.92, 0.86],
            );
        }
    }

    let tail = joint(commands, body, Transform::from_xyz(0.0, -1.1, -12.8));
    for (x, length, material) in [
        (-4.2, 10.8, &assets.blue),
        (4.2, 10.8, &assets.blue),
        (-1.6, 13.7, &assets.teal),
        (1.6, 13.7, &assets.red),
    ] {
        let feather = ball(
            commands,
            tail,
            material,
            [x, 0.0, -length * 0.75],
            [2.7, 1.35, length],
        );
        commands
            .entity(feather)
            .entry::<Transform>()
            .and_modify(move |mut tf| {
                tf.rotation = Quat::from_rotation_y(-x * 0.033);
            });
    }

    let mut wings = [Entity::PLACEHOLDER; 2];
    let mut tips = wings;
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let wing = joint(commands, body, Transform::from_xyz(side * 7.0, 1.9, 2.1));
        wings[i] = wing;
        ball(
            commands,
            wing,
            &assets.ruby,
            [side * 4.4, -0.35, -1.1],
            [7.8, 2.3, 7.5],
        );
        ball(
            commands,
            wing,
            &assets.red,
            [side * 6.15, 0.8, 0.35],
            [8.2, 2.35, 6.4],
        );
        ball(
            commands,
            wing,
            &assets.yellow,
            [side * 11.2, 0.32, -1.7],
            [5.1, 1.85, 7.1],
        );
        let tip = joint(commands, wing, Transform::from_xyz(side * 13.0, 0.0, -1.9));
        tips[i] = tip;
        for (index, (x, z, length)) in [
            (10.5, -4.2, 10.9),
            (8.5, -7.5, 10.5),
            (5.5, -9.2, 9.6),
            (2.1, -10.4, 8.5),
        ]
        .into_iter()
        .enumerate()
        {
            let color = if index % 2 == 0 {
                &assets.blue
            } else {
                &assets.teal
            };
            let feather = ball(
                commands,
                tip,
                color,
                [side * x, 0.0, z],
                [length, 1.35, 2.55],
            );
            commands
                .entity(feather)
                .entry::<Transform>()
                .and_modify(move |mut tf| {
                    tf.rotation = Quat::from_rotation_y(side * (0.32 + index as f32 * 0.17));
                });
        }
        ball(
            commands,
            tip,
            &assets.teal,
            [side * 4.4, 0.85, -3.0],
            [7.8, 1.4, 4.7],
        );
    }
    commands.entity(root).insert(ParrotModel {
        body,
        head,
        jaw,
        wings,
        tips,
        feet,
        tail,
        shadow,
    });
    root
}

fn twig(
    commands: &mut Commands,
    assets: &ParrotAssets,
    parent: Entity,
    material: &Handle<StandardMaterial>,
    start: Vec3,
    end: Vec3,
    radius: f32,
) {
    let delta = end - start;
    mesh(
        commands,
        parent,
        &assets.stick,
        material,
        Transform::from_translation((start + end) * 0.5)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, delta.normalize()))
            .with_scale(Vec3::new(radius, delta.length() + 1.0, radius)),
    );
}

fn peck_reach(parrot: &Parrot) -> f32 {
    if !matches!(parrot.action, Action::Eat) {
        return 0.0;
    }
    let phase = parrot.peck_elapsed / PECK_TIME;
    if phase <= PECK_IMPACT {
        ease((phase - 0.28) / (PECK_IMPACT - 0.28))
    } else {
        1.0 - ease((phase - PECK_IMPACT) / (1.0 - PECK_IMPACT))
    }
}

fn bird_pose(parrot: &Parrot, time: f32) -> Transform {
    let flap = (time * 18.0).sin();
    let yaw = parrot.heading.x.atan2(-parrot.heading.y / TILT.sin());
    let mut pitch = 0.08 * flap;
    let mut bank = 0.09 * (time * 4.4).sin();
    match parrot.action {
        Action::Dive(_) | Action::Fetch(_) => pitch += 0.34,
        Action::Carry { .. } => pitch = -0.14 + 0.08 * flap,
        Action::Windup { elapsed, side, .. } => {
            let windup = ease(elapsed / WINDUP);
            let swing = ease((elapsed - WINDUP) / SWING_TIME);
            bank = side * (-0.62 * windup + 1.27 * swing);
            pitch = -0.22 * windup + 0.70 * swing;
        }
        Action::Swipe { elapsed, side, .. } => {
            let follow = 1.0 - ease(elapsed / RECOVERY);
            bank = side * 0.65 * follow;
            pitch = 0.48 * follow;
        }
        _ => {}
    }
    let air = parrot.position.extend(parrot.altitude + 2.3 * flap);
    let flight = Quat::from_rotation_x(TILT)
        * Quat::from_rotation_y(yaw)
        * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, bank);
    let aim = nest_food_position().truncate() - NEST_PERCH;
    let turn = aim.to_angle() + std::f32::consts::FRAC_PI_2;
    let sitting =
        Quat::from_rotation_z(turn) * Quat::from_rotation_x(1.27 + 0.14 * peck_reach(parrot));
    // Both feet stay on the rim while the body leans into the bowl.
    let on_rim = parrot.position.extend(RIM_HEIGHT) - sitting * FOOT_CONTACT;
    let landing = ease(parrot.perch);
    Transform::from_translation(air.lerp(on_rim, landing))
        .with_rotation(flight.slerp(sitting, landing))
}

fn head_pose(parrot: &Parrot, body: &Transform, radius: f32) -> Transform {
    let reach = peck_reach(parrot);
    let raised = Quat::from_rotation_x(-0.25 * ease(parrot.perch));
    let mut head = Transform::from_translation(HEAD_ORIGIN).with_rotation(raised);
    if reach > 0.0 {
        let food = nest_food_position();
        let pivot = body.transform_point(HEAD_ORIGIN);
        let radius = radius * nest_food_scale(parrot.chewing);
        let surface = food + (pivot - food).normalize() * radius;
        let target = body.rotation.inverse() * (surface - body.translation);
        let direction = (target - HEAD_ORIGIN).try_normalize().unwrap_or(Vec3::Z);
        let aim = Quat::from_rotation_arc(BILL_TIP.normalize(), direction);
        let strike = target - aim * BILL_TIP;
        head.translation = head.translation.lerp(strike, reach);
        head.rotation = raised.slerp(aim, reach);
    }
    head
}

pub(super) fn food_in_beak(parrot: &Parrot, time: f32, origin: Vec3, radius: f32) -> Vec3 {
    let body = bird_pose(parrot, time);
    let head = head_pose(parrot, &body, radius);
    let berry_center = BILL_TIP + Vec3::new(0.0, -0.23 * radius, 0.82 * radius);
    origin + body.transform_point(head.transform_point(berry_center))
}

pub(super) fn animate(
    time: Res<Time>,
    state: Res<State<GameState>>,
    parrots: Query<&Parrot>,
    fruits: Query<&Fruit>,
    models: Query<(&ChildOf, &ParrotModel)>,
    mut transforms: Query<&mut Transform>,
) {
    let time = time.elapsed_secs();
    let resting = Parrot::default();
    for (parent, model) in &models {
        let active = parrots.get(parent.parent()).ok();
        let bird = match (*state.get(), active) {
            (GameState::Playing, Some(bird)) => bird,
            (_, Some(_)) => continue,
            _ => &resting,
        };
        let phase = time + bird.orbit * 0.11;
        let radius = bird
            .stored
            .and_then(|target| fruits.get(target).ok())
            .map_or(0.0, |fruit| fruit.kind.stats().radius);
        let body = bird_pose(bird, time);
        if let Ok(mut tf) = transforms.get_mut(model.body) {
            *tf = body;
        }
        if let Ok(mut tf) = transforms.get_mut(model.shadow) {
            tf.translation = (bird.position + Vec2::new(5.0, -7.0)).extend(2.0);
            tf.scale = Vec3::new(
                15.0 + bird.altitude * 0.06,
                7.0 + bird.altitude * 0.03,
                0.28,
            );
        }
        let flapping = (phase * 20.0).sin() * 0.82;
        let tucked = ease(bird.perch);
        let flare = (std::f32::consts::PI * bird.perch).sin();
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let (flap, fold) = match bird.action {
                Action::Windup {
                    elapsed,
                    side: strike,
                    ..
                } => {
                    let windup = ease(elapsed / WINDUP);
                    let sweep = ease((elapsed - WINDUP) / SWING_TIME);
                    if side == strike {
                        (
                            flapping.lerp(1.24, windup).lerp(-0.42, sweep),
                            0.47 * windup - 1.53 * sweep,
                        )
                    } else {
                        (flapping.lerp(-0.32, windup) + 0.46 * sweep, 0.58 * sweep)
                    }
                }
                Action::Swipe {
                    elapsed,
                    side: strike,
                    ..
                } => {
                    let recovery = ease(elapsed / RECOVERY);
                    let (spread, fold): (f32, f32) = if side == strike {
                        (-0.42, -1.06)
                    } else {
                        (0.14, 0.58)
                    };
                    (spread.lerp(flapping, recovery), fold.lerp(0.09, recovery))
                }
                _ => (
                    flapping * (1.0 - tucked) + 0.64 * flare + 0.2 * tucked,
                    0.09 + 1.15 * tucked,
                ),
            };
            if let Ok(mut tf) = transforms.get_mut(model.wings[i]) {
                tf.rotation =
                    Quat::from_rotation_z(side * flap) * Quat::from_rotation_y(side * fold);
            }
            if let Ok(mut tf) = transforms.get_mut(model.tips[i]) {
                tf.rotation = Quat::from_rotation_z(-side * flap * 0.34)
                    * Quat::from_rotation_y(side * fold * 0.34);
            }
            if let Ok(mut tf) = transforms.get_mut(model.feet[i]) {
                tf.translation.y = -7.5 + 2.5 * (1.0 - tucked);
                tf.rotation = Quat::from_rotation_x(0.72 * (1.0 - tucked));
            }
        }
        if let Ok(mut tf) = transforms.get_mut(model.tail) {
            tf.rotation = Quat::from_rotation_x(
                -0.15 - flapping * (1.0 - tucked) * 0.15 + 0.18 * peck_reach(bird),
            );
        }
        if let Ok(mut tf) = transforms.get_mut(model.head) {
            *tf = head_pose(bird, &body, radius);
        }
        if let Ok(mut tf) = transforms.get_mut(model.jaw) {
            let opening = match bird.action {
                Action::Carry { .. } => 0.44,
                Action::Land {
                    elapsed,
                    carrying: true,
                } => 0.44 + 0.26 * ease((elapsed - LAND_TIME) / 0.10),
                Action::Eat => 0.35 * peck_reach(bird),
                _ => 0.0,
            };
            tf.rotation = Quat::from_rotation_x(opening);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peck_reaches_the_berry_with_both_feet_on_the_rim() {
        let mut bird = Parrot {
            position: NEST_PERCH,
            perch: 1.0,
            action: Action::Eat,
            ..default()
        };
        let resting = bird_pose(&bird, 0.0);
        bird.peck_elapsed = PECK_TIME * PECK_IMPACT;
        let leaning = bird_pose(&bird, 0.0);
        for side in [-5.0, 5.0] {
            let toes = FOOT_CONTACT + Vec3::X * side;
            assert!(
                resting
                    .transform_point(toes)
                    .abs_diff_eq(leaning.transform_point(toes), 0.001)
            );
        }
        let radius = FruitKind::Grape.stats().radius;
        let head = head_pose(&bird, &leaning, radius);
        let contact = leaning.transform_point(head.transform_point(BILL_TIP));
        assert!(
            (contact.distance(nest_food_position()) - radius * nest_food_scale(0.0)).abs() < 0.001
        );
    }
}
