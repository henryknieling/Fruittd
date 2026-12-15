use bevy::prelude::*;

use super::{
    DEFAULT_FACING, HELD_FRUIT_Z, Monkey, RELEASE, TAIL_REACH, Tail, held_nut_position,
    throwing_hand,
};
use crate::{
    GameState,
    config::FruitKind,
    economy::RumpRig,
    enemy::Fruit,
    tower_models::{joint, mesh},
};

const TILT: f32 = 0.43;
const YAW: f32 = 0.90;
const TORSO_HOME: Vec3 = Vec3::new(0.0, 0.0, 0.0);
const ARM_ORIGIN: Vec3 = Vec3::new(8.5, 6.0, 2.0);

const TAIL_BASE: Vec3 = Vec3::new(0.0, -5.0, -10.0);
const TAIL_REST: [[f32; 3]; 8] = [
    [0.0, 0.0, 0.0],
    [-4.7, -1.0, -6.0],
    [-11.2, -0.5, -12.0],
    [-17.2, 3.5, -16.3],
    [-19.0, 10.1, -17.8],
    [-15.6, 15.1, -17.6],
    [-9.9, 15.4, -15.1],
    [-7.2, 12.1, -13.1],
];
const COIL_PIECES: usize = 9;

struct TailPiece {
    shaft: Entity,
    end: Entity,
}

#[derive(Resource)]
pub struct MonkeyAssets {
    sphere: Handle<Mesh>,
    tube: Handle<Mesh>,
    fur: Handle<StandardMaterial>,
    lighter_fur: Handle<StandardMaterial>,
    skin: Handle<StandardMaterial>,
    muzzle: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    shine: Handle<StandardMaterial>,
    shell: Handle<StandardMaterial>,
    shell_ridge: Handle<StandardMaterial>,
    shadow: Handle<StandardMaterial>,
    pub(super) grape_material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(super) struct MonkeyModel {
    body: Entity,
    torso: Entity,
    head: Entity,
    eyes: [Entity; 2],
    upper_arm: Entity,
    forearm: Entity,
    elbow: Entity,
    hand: Entity,
    nut: Entity,
    tail: [TailPiece; TAIL_REST.len() - 1],
    coil: [TailPiece; COIL_PIECES],
}

pub(super) fn prepare_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shadow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.11, 0.12, 0.07, 0.23),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let grape_material = materials.add(StandardMaterial {
        base_color: FruitKind::Grape.stats().color,
        unlit: true,
        ..default()
    });
    let mut surface = |r, g, b, roughness| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: roughness,
            ..default()
        })
    };
    commands.insert_resource(MonkeyAssets {
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(24, 16)),
        tube: meshes.add(ConicalFrustum {
            radius_top: 0.88,
            radius_bottom: 1.0,
            height: 1.0,
        }),
        fur: surface(0.55, 0.30, 0.16, 0.80),
        lighter_fur: surface(0.64, 0.36, 0.20, 0.76),
        skin: surface(0.88, 0.61, 0.41, 0.75),
        muzzle: surface(0.96, 0.72, 0.49, 0.72),
        dark: surface(0.19, 0.105, 0.076, 0.43),
        shine: surface(1.0, 0.92, 0.77, 0.52),
        shell: surface(0.53, 0.26, 0.085, 0.74),
        shell_ridge: surface(0.92, 0.60, 0.27, 0.75),
        shadow,
        grape_material,
    });
}

pub fn spawn_nut(commands: &mut Commands, assets: &MonkeyAssets, parent: Entity) {
    ball(
        commands,
        assets,
        parent,
        &assets.shell,
        [0.0, 0.0, 0.0],
        [5.15, 6.1, 4.65],
    );
    ball(
        commands,
        assets,
        parent,
        &assets.shell_ridge,
        [0.0, -3.1, 0.0],
        [4.75, 2.45, 4.26],
    );
    ball(
        commands,
        assets,
        parent,
        &assets.shell_ridge,
        [0.0, 5.45, 0.0],
        [1.32, 1.50, 1.35],
    );
}

pub fn spawn_model(commands: &mut Commands, assets: &MonkeyAssets, parent: Entity) -> Entity {
    let root = joint(commands, parent, Transform::default());
    ball(
        commands,
        assets,
        root,
        &assets.shadow,
        [0.0, -11.2, -25.0],
        [22.0, 10.1, 0.4],
    );
    let rig = joint(commands, root, Transform::IDENTITY);
    let body = joint(commands, rig, Transform::from_rotation(view_rotation(YAW)));
    commands.entity(rig).insert(RumpRig::forward_z(
        parent,
        body,
        Vec3::new(0.0, -12.0, 8.0),
        Vec3::new(0.0, -5.0, -11.0),
        0.59,
    ));

    for side in [-1.0, 1.0] {
        ball(
            commands,
            assets,
            body,
            &assets.fur,
            [side * 8.7, -7.5, 0.0],
            [6.8, 8.2, 6.9],
        );
        ball(
            commands,
            assets,
            body,
            &assets.skin,
            [side * 9.2, -12.6, 6.4],
            [5.6, 3.2, 6.8],
        );
    }
    let torso = joint(commands, body, Transform::from_translation(TORSO_HOME));
    ball(
        commands,
        assets,
        torso,
        &assets.fur,
        [0.0, 1.5, -2.0],
        [12.4, 15.2, 10.8],
    );
    ball(
        commands,
        assets,
        torso,
        &assets.lighter_fur,
        [0.0, -0.4, 4.1],
        [10.0, 11.6, 6.9],
    );
    ball(
        commands,
        assets,
        torso,
        &assets.skin,
        [0.0, -3.1, 8.1],
        [6.9, 8.5, 3.2],
    );
    mesh(
        commands,
        torso,
        &assets.tube,
        &assets.fur,
        connector(Vec3::new(-8.9, 5.0, 0.0), Vec3::new(-13.8, -8.1, 7.3), 4.3),
    );
    ball(
        commands,
        assets,
        torso,
        &assets.skin,
        [-13.9, -8.0, 7.6],
        [4.6, 3.6, 4.4],
    );

    let head = joint(commands, torso, Transform::from_xyz(0.0, 18.0, 1.5));
    ball(
        commands,
        assets,
        head,
        &assets.fur,
        [0.0, 1.2, -1.0],
        [14.1, 13.45, 11.8],
    );
    ball(
        commands,
        assets,
        head,
        &assets.fur,
        [-2.4, 11.9, 1.7],
        [5.1, 4.6, 6.0],
    );
    ball(
        commands,
        assets,
        head,
        &assets.skin,
        [0.0, 1.2, 7.8],
        [11.0, 9.5, 5.4],
    );
    ball(
        commands,
        assets,
        head,
        &assets.muzzle,
        [0.0, -4.7, 11.6],
        [9.4, 5.45, 5.1],
    );
    ball(
        commands,
        assets,
        head,
        &assets.lighter_fur,
        [0.0, -7.65, 14.6],
        [3.7, 0.73, 1.4],
    );
    let eyes = [-1.0, 1.0].map(|side| {
        ball(
            commands,
            assets,
            head,
            &assets.fur,
            [side * 13.3, 0.8, -1.0],
            [5.8, 6.3, 3.4],
        );
        ball(
            commands,
            assets,
            head,
            &assets.skin,
            [side * 14.65, 0.8, 1.2],
            [3.95, 4.5, 2.1],
        );
        ball(
            commands,
            assets,
            head,
            &assets.lighter_fur,
            [side * 1.25, -2.3, 15.7],
            [0.62, 0.57, 0.5],
        );
        let eye = joint(commands, head, Transform::from_xyz(side * 4.7, 3.2, 12.05));
        ball(
            commands,
            assets,
            eye,
            &assets.dark,
            [0.0, 0.0, 0.0],
            [1.8, 2.1, 1.05],
        );
        ball(
            commands,
            assets,
            eye,
            &assets.shine,
            [0.32, 0.53, 0.90],
            [0.53, 0.55, 0.33],
        );
        eye
    });

    let upper_arm = mesh(
        commands,
        rig,
        &assets.tube,
        &assets.fur,
        Transform::default(),
    );
    let forearm = mesh(
        commands,
        rig,
        &assets.tube,
        &assets.lighter_fur,
        Transform::default(),
    );
    let elbow = ball(
        commands,
        assets,
        rig,
        &assets.lighter_fur,
        [0.0; 3],
        [3.55; 3],
    );
    let hand = joint(
        commands,
        rig,
        Transform::from_translation(throwing_hand(DEFAULT_FACING, 0.0)),
    );
    ball(
        commands,
        assets,
        hand,
        &assets.skin,
        [0.0, 0.0, 0.0],
        [4.4, 3.9, 3.6],
    );
    ball(
        commands,
        assets,
        hand,
        &assets.muzzle,
        [2.4, 1.3, 1.8],
        [2.1, 2.5, 1.8],
    );
    let nut = joint(
        commands,
        rig,
        Transform::from_translation(held_nut_position(DEFAULT_FACING, 0.0)),
    );
    commands.entity(nut).insert(Visibility::Hidden);
    spawn_nut(commands, assets, nut);

    let mut tail_piece = || TailPiece {
        shaft: mesh(
            commands,
            rig,
            &assets.tube,
            &assets.fur,
            Transform::default(),
        ),
        end: mesh(
            commands,
            rig,
            &assets.sphere,
            &assets.fur,
            Transform::default(),
        ),
    };
    let tail = std::array::from_fn(|_| tail_piece());
    let coil = std::array::from_fn(|_| tail_piece());
    commands.entity(root).insert(MonkeyModel {
        body,
        torso,
        head,
        eyes,
        upper_arm,
        forearm,
        elbow,
        hand,
        nut,
        tail,
        coil,
    });
    root
}

fn ball(
    commands: &mut Commands,
    assets: &MonkeyAssets,
    parent: Entity,
    material: &Handle<StandardMaterial>,
    center: [f32; 3],
    scale: [f32; 3],
) -> Entity {
    mesh(
        commands,
        parent,
        &assets.sphere,
        material,
        Transform::from_translation(Vec3::from_array(center)).with_scale(Vec3::from_array(scale)),
    )
}

fn connector(start: Vec3, end: Vec3, width: f32) -> Transform {
    let span = end - start;
    Transform::from_translation((start + end) / 2.0)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::Y,
            span.try_normalize().unwrap_or(Vec3::Y),
        ))
        .with_scale(Vec3::new(width, span.length().max(0.05), width))
}

fn view_rotation(yaw: f32) -> Quat {
    Quat::from_rotation_x(TILT) * Quat::from_rotation_y(yaw)
}

pub(super) fn facing_rotation(direction: Vec2) -> Quat {
    view_rotation(direction.x.atan2(-direction.y / TILT.sin()))
}

pub(super) fn animate(
    time: Res<Time>,
    state: Option<Res<State<GameState>>>,
    models: Query<(&MonkeyModel, &ChildOf)>,
    monkeys: Query<(&Monkey, &Transform)>,
    fruits: Query<(&Fruit, &Transform)>,
    mut poses: Query<&mut Transform, (Without<Monkey>, Without<Fruit>)>,
    mut visibility: Query<&mut Visibility>,
) {
    let playing = state.is_none_or(|value| *value.get() == GameState::Playing);
    for (model, parent) in &models {
        let t = time.elapsed_secs() + parent.parent().index_u32() as f32 * 0.47;
        let (direction, motion, tail, origin) =
            if playing && let Ok((monkey, tf)) = monkeys.get(parent.parent()) {
                (
                    monkey.facing,
                    monkey.motion,
                    monkey.tail,
                    tf.translation.truncate(),
                )
            } else {
                (DEFAULT_FACING, None, Tail::Idle, Vec2::ZERO)
            };
        let elapsed = motion.map_or(0.0, |throw| throw.elapsed);
        let windup = (elapsed / 0.21).clamp(0.0, 1.0);
        let snap = ((elapsed - 0.21) / (RELEASE - 0.21)).clamp(0.0, 1.0);
        let return_to_idle =
            ((super::FOLLOW_THROUGH - elapsed) / (super::FOLLOW_THROUGH - RELEASE)).clamp(0.0, 1.0);
        let twist = (-0.40 * windup + 0.68 * snap) * return_to_idle;
        let desired = facing_rotation(direction);
        let facing = {
            let mut tf = poses.get_mut(model.body).unwrap();
            tf.rotation = if motion.is_some() {
                desired
            } else {
                tf.rotation
                    .slerp(desired, (time.delta_secs() * 18.0).min(1.0))
            };
            tf.rotation
        };
        let torso = Transform::from_translation(TORSO_HOME + Vec3::Y * ((t * 2.5).sin() * 0.43))
            .with_rotation(
                Quat::from_rotation_y(twist) * Quat::from_rotation_x(snap * return_to_idle * 0.18),
            );
        *poses.get_mut(model.torso).unwrap() = torso;
        let chew = if matches!(tail, Tail::Eat { elapsed, .. } if elapsed > super::TAIL_LIFT) {
            (t * 17.0).sin() * 0.075
        } else {
            0.0
        };
        poses.get_mut(model.head).unwrap().rotation = Quat::from_rotation_y(-twist * 0.59)
            * Quat::from_rotation_z((t * 1.24).sin() * 0.047)
            * Quat::from_rotation_x(chew);
        let blink = ((t.rem_euclid(4.0) - 0.075).abs() * 18.0).clamp(0.12, 1.0);
        for eye in model.eyes {
            poses.get_mut(eye).unwrap().scale.y = blink;
        }

        let shoulder = facing * torso.transform_point(ARM_ORIGIN);
        let hand = throwing_hand(direction, elapsed);
        let elbow = shoulder.lerp(hand, 0.48) + facing * Vec3::X * (5.0 - snap * 2.5);
        *poses.get_mut(model.upper_arm).unwrap() = connector(shoulder, elbow, 4.05);
        *poses.get_mut(model.forearm).unwrap() = connector(elbow, hand, 3.55);
        poses.get_mut(model.elbow).unwrap().translation = elbow;
        poses.get_mut(model.hand).unwrap().translation = hand;

        poses.get_mut(model.nut).unwrap().translation = held_nut_position(direction, elapsed);
        let mut nut = visibility.get_mut(model.nut).unwrap();
        let wanted = if motion.is_some() && elapsed < RELEASE {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *nut != wanted {
            *nut = wanted;
        }
        let target = match tail {
            Tail::Idle => None,
            Tail::Reach { target, elapsed } => fruits.get(target).ok().map(|(_, tf)| TailPose {
                center: tf.translation.truncate() - origin,
                reach: (elapsed / TAIL_REACH).clamp(0.0, 1.0),
                radii: None,
            }),
            Tail::Eat { target, .. } => fruits
                .get(target)
                .ok()
                .filter(|(fruit, _)| fruit.hp > 0.0)
                .and_then(|(fruit, tf)| {
                    let meal = fruit.meal.as_ref()?;
                    let radius = fruit.kind.stats().radius;
                    Some(TailPose {
                        center: tf.translation.truncate() - origin,
                        reach: 1.0,
                        radii: Some((radius * meal.scale.x, radius * tf.scale.x)),
                    })
                }),
        };
        pose_tail(model, facing, t, target, &mut poses, &mut visibility);
    }
}

struct TailPose {
    center: Vec2,
    reach: f32,
    radii: Option<(f32, f32)>,
}

fn tail_coil(start: Vec2, fruit: Vec2, full_radius: f32, current_radius: f32) -> (Vec2, Vec2, f32) {
    let direction = (start - fruit).try_normalize().unwrap_or(Vec2::Y);
    // Shift the fixed-size curl to keep its inner side against the shrinking fruit.
    let center = fruit - direction * (full_radius - current_radius);
    (center, direction, full_radius + 1.4)
}

fn pose_tail(
    model: &MonkeyModel,
    facing: Quat,
    time: f32,
    target: Option<TailPose>,
    poses: &mut Query<&mut Transform, (Without<Monkey>, Without<Fruit>)>,
    visibility: &mut Query<&mut Visibility>,
) {
    let start = facing * TAIL_BASE;
    let rest_rotation = Quat::from_rotation_y((time * 2.1).sin() * 0.17);
    let coil = target.as_ref().and_then(|target| {
        let (full, current) = target.radii?;
        Some(tail_coil(start.truncate(), target.center, full, current))
    });
    let bend = target.map(|target| {
        let edge = coil.map_or(target.center, |(center, direction, radius)| {
            center + direction * radius
        });
        let tip = edge.extend(if coil.is_some() { HELD_FRUIT_Z } else { 27.0 });
        let guide = start.lerp(tip, 0.48) - Vec3::Y * 12.0;
        (tip, guide, target.reach)
    });
    let mut previous = start;
    for (index, piece) in model.tail.iter().enumerate() {
        let rest = facing * (TAIL_BASE + rest_rotation * Vec3::from_array(TAIL_REST[index + 1]));
        let point = bend.map_or(rest, |(tip, guide, progress)| {
            let u = (index + 1) as f32 / model.tail.len() as f32;
            let bent = start.lerp(guide, u).lerp(guide.lerp(tip, u), u);
            rest.lerp(bent, progress * progress * (3.0 - 2.0 * progress))
        });
        let width = 2.45 - index as f32 * 0.13;
        place_tail_piece(piece, previous, point, width, poses);
        previous = point;
    }
    for (index, piece) in model.coil.iter().enumerate() {
        if let Some((center, direction, radius)) = coil {
            let u = (index + 1) as f32 / COIL_PIECES as f32;
            let point = (center + Vec2::from_angle(5.3 * u).rotate(direction) * radius)
                .extend(HELD_FRUIT_Z + u * 4.0);
            place_tail_piece(piece, previous, point, 1.58 - u * 0.46, poses);
            previous = point;
        }
        for entity in [piece.shaft, piece.end] {
            let mut shown = visibility.get_mut(entity).unwrap();
            let next = if coil.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *shown != next {
                *shown = next;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tail_curl_keeps_its_size_and_contact_as_fruit_shrinks() {
        let start = Vec2::new(-8.0, -6.0);
        let fruit = Vec2::new(23.0, 16.0);
        for current in [12.0, 8.0, 3.0, 0.72] {
            let (center, direction, radius) = tail_coil(start, fruit, 12.0, current);
            assert_eq!(radius, 13.4);
            let contact = center + direction * radius;
            assert!((contact.distance(fruit) - current - 1.4).abs() < 0.001);
        }
    }
}

fn place_tail_piece(
    piece: &TailPiece,
    start: Vec3,
    end: Vec3,
    width: f32,
    poses: &mut Query<&mut Transform, (Without<Monkey>, Without<Fruit>)>,
) {
    *poses.get_mut(piece.shaft).unwrap() = connector(start, end, width);
    *poses.get_mut(piece.end).unwrap() =
        Transform::from_translation(end).with_scale(Vec3::splat(width * 0.89));
}
