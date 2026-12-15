use bevy::prelude::*;

use super::{Elephant, GRAB_TIME, STOMP_END, STOMP_HIT, Strike, TUSK_END, TUSK_HIT, Trunk};
use crate::{
    GameState,
    config::TowerStats,
    economy::RumpRig,
    enemy::Fruit,
    tower_models::{joint, mesh},
};

const VIEW_TILT: f32 = 0.65;
const IDLE_YAW: f32 = 0.94;
const HEAD_HOME: Vec3 = Vec3::new(0.0, 10.0, 14.5);
const TRUNK_BASE: Vec3 = Vec3::new(0.0, -3.2, 14.3);
const STOMP_FOOT: Vec3 = Vec3::new(11.0, -15.0, 14.0);
const STOMP_SHOULDER: Vec3 = Vec3::new(11.0, 0.5, 12.0);
const SHAFT_PIECES: usize = 7;
const CURL_PIECES: usize = 10;

#[derive(Resource)]
pub struct ElephantAssets {
    sphere: Handle<Mesh>,
    tube: Handle<Mesh>,
    skin: Handle<StandardMaterial>,
    forehead: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    inner_ear: Handle<StandardMaterial>,
    ivory: Handle<StandardMaterial>,
    shadow: Handle<StandardMaterial>,
    disk: Handle<Mesh>,
    ring: Handle<Mesh>,
    windup: Handle<ColorMaterial>,
    impact: Handle<ColorMaterial>,
    rim: Handle<ColorMaterial>,
}

struct Segment {
    shaft: Entity,
    end: Entity,
}

#[derive(Component)]
pub(super) struct ElephantModel {
    body: Entity,
    head: Entity,
    ears: [Entity; 2],
    eyes: [Entity; 2],
    front_leg: Entity,
    front_foot: Entity,
    trunk: [Segment; SHAFT_PIECES],
    curl: [Segment; CURL_PIECES],
    ground: [Entity; 4],
}

pub(super) fn prepare_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut colors: ResMut<Assets<ColorMaterial>>,
) {
    let shadow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.09, 0.14, 0.12, 0.24),
        alpha_mode: AlphaMode::Blend,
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
    commands.insert_resource(ElephantAssets {
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(24, 16)),
        tube: meshes.add(ConicalFrustum {
            radius_top: 0.89,
            radius_bottom: 1.0,
            height: 1.0,
        }),
        skin: surface(0.43, 0.52, 0.64, 0.76),
        forehead: surface(0.50, 0.59, 0.70, 0.73),
        dark: surface(0.20, 0.24, 0.30, 0.80),
        inner_ear: surface(0.73, 0.53, 0.61, 0.80),
        ivory: surface(1.0, 0.91, 0.71, 0.51),
        shadow,
        disk: meshes.add(Circle::new(1.0)),
        ring: meshes.add(Annulus::new(0.959, 1.0)),
        windup: colors.add(Color::srgba(1.0, 0.74, 0.29, 0.29)),
        impact: colors.add(Color::srgba(1.0, 0.84, 0.47, 0.58)),
        rim: colors.add(Color::srgba(1.0, 0.93, 0.67, 0.88)),
    });
}

pub fn spawn_model(commands: &mut Commands, assets: &ElephantAssets, parent: Entity) -> Entity {
    let root = joint(commands, parent, Transform::default());
    let ball = |commands: &mut Commands, parent, material, pos, scale| {
        mesh(
            commands,
            parent,
            &assets.sphere,
            material,
            Transform::from_translation(Vec3::from_array(pos)).with_scale(Vec3::from_array(scale)),
        )
    };
    ball(
        commands,
        root,
        &assets.shadow,
        [0.0, -12.0, -32.0],
        [30.0, 15.0, 0.45],
    );
    let rig = joint(commands, root, Transform::IDENTITY);
    let body = joint(
        commands,
        rig,
        Transform::from_rotation(view_rotation(IDLE_YAW)),
    );
    commands.entity(rig).insert(RumpRig::forward_z(
        parent,
        body,
        Vec3::new(0.0, -17.5, 14.0),
        Vec3::new(0.0, 0.0, -32.0),
        0.41,
    ));
    ball(
        commands,
        body,
        &assets.skin,
        [0.0, 0.7, -6.2],
        [20.5, 16.7, 26.0],
    );
    ball(
        commands,
        body,
        &assets.forehead,
        [0.0, 1.0, 7.5],
        [17.6, 14.5, 16.2],
    );
    for (x, z) in [(-11.0, -17.5), (11.0, -16.3), (-11.0, 13.0)] {
        ball(commands, body, &assets.skin, [x, -7.5, z], [6.9, 10.8, 6.6]);
        ball(
            commands,
            body,
            &assets.forehead,
            [x, -15.5, z + 1.0],
            [7.3, 3.8, 7.1],
        );
        for toe in [-2.7, 0.0, 2.7] {
            ball(
                commands,
                body,
                &assets.ivory,
                [x + toe, -16.1, z + 6.8],
                [1.18, 1.25, 1.0],
            );
        }
    }
    let front_leg = mesh(
        commands,
        body,
        &assets.tube,
        &assets.skin,
        connector(STOMP_FOOT, STOMP_SHOULDER, 6.9),
    );
    let front_foot = joint(commands, body, Transform::from_translation(STOMP_FOOT));
    ball(
        commands,
        front_foot,
        &assets.forehead,
        [0.0, 0.0, 0.0],
        [7.25, 3.9, 7.45],
    );
    for x in [-2.7, 0.0, 2.7] {
        ball(
            commands,
            front_foot,
            &assets.ivory,
            [x, -0.75, 6.5],
            [1.24, 1.25, 1.0],
        );
    }

    let tail_start = Vec3::new(0.0, 1.0, -29.0);
    let tail_end = Vec3::new(2.5, -9.0, -34.0);
    mesh(
        commands,
        body,
        &assets.tube,
        &assets.skin,
        connector(tail_start, tail_end, 1.7),
    );
    ball(
        commands,
        body,
        &assets.dark,
        tail_end.to_array(),
        [2.4, 3.5, 2.25],
    );

    let head = joint(commands, body, Transform::from_translation(HEAD_HOME));
    ball(
        commands,
        head,
        &assets.forehead,
        [0.0, 1.4, 1.3],
        [14.5, 13.3, 13.9],
    );
    ball(
        commands,
        head,
        &assets.skin,
        [0.0, -7.6, 6.5],
        [11.4, 6.3, 10.7],
    );
    let ears = [-1.0, 1.0].map(|side| {
        let ear = joint(commands, head, Transform::from_xyz(11.0 * side, 1.5, -3.9));
        ball(
            commands,
            ear,
            &assets.skin,
            [7.0 * side, -1.0, -0.5],
            [10.0, 12.5, 3.4],
        );
        ball(
            commands,
            ear,
            &assets.inner_ear,
            [8.4 * side, -0.9, 1.35],
            [6.7, 9.3, 2.3],
        );
        ear
    });
    let eyes = [-1.0, 1.0].map(|side| {
        ball(
            commands,
            head,
            &assets.skin,
            [8.7 * side, 4.7, 9.0],
            [4.1, 2.9, 3.8],
        );
        let eye = joint(commands, head, Transform::from_xyz(9.0 * side, 4.2, 11.6));
        ball(
            commands,
            eye,
            &assets.dark,
            [0.0, 0.0, 0.0],
            [2.05, 2.13, 1.05],
        );
        ball(
            commands,
            eye,
            &assets.ivory,
            [0.36, 0.54, 0.89],
            [0.55, 0.55, 0.36],
        );
        eye
    });
    for side in [-1.0, 1.0] {
        let points = [
            Vec3::new(8.7 * side, -6.6, 10.9),
            Vec3::new(11.4 * side, -8.1, 17.5),
            Vec3::new(12.4 * side, -6.5, 24.7),
            Vec3::new(13.0 * side, -2.4, 28.5),
        ];
        for (index, edge) in points.windows(2).enumerate() {
            let r = [3.1, 2.36, 1.23][index];
            mesh(
                commands,
                head,
                &assets.tube,
                &assets.ivory,
                connector(edge[0], edge[1], r),
            );
            ball(
                commands,
                head,
                &assets.ivory,
                edge[1].to_array(),
                [r * 0.68; 3],
            );
        }
    }
    let mut segment = || {
        let shaft = mesh(
            commands,
            rig,
            &assets.tube,
            &assets.forehead,
            Transform::default(),
        );
        let end = mesh(
            commands,
            rig,
            &assets.sphere,
            &assets.forehead,
            Transform::default(),
        );
        Segment { shaft, end }
    };
    let trunk = std::array::from_fn(|_| segment());
    let curl = std::array::from_fn(|_| segment());
    let mut effect = |mesh: &Handle<Mesh>, paint: &Handle<ColorMaterial>| {
        commands
            .spawn((
                Mesh2d(mesh.clone()),
                MeshMaterial2d(paint.clone()),
                Transform::default(),
                Visibility::Hidden,
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id()
    };
    let ground = [
        effect(&assets.disk, &assets.windup),
        effect(&assets.ring, &assets.rim),
        effect(&assets.ring, &assets.rim),
        effect(&assets.ring, &assets.rim),
    ];

    commands.entity(root).insert(ElephantModel {
        body,
        head,
        ears,
        eyes,
        front_leg,
        front_foot,
        trunk,
        curl,
        ground,
    });
    root
}

fn view_rotation(yaw: f32) -> Quat {
    Quat::from_rotation_x(VIEW_TILT) * Quat::from_rotation_y(yaw)
}

fn connector(start: Vec3, end: Vec3, width: f32) -> Transform {
    let span = end - start;
    let direction = span.try_normalize().unwrap_or(Vec3::Y);
    Transform::from_translation((start + end) / 2.0)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, direction))
        .with_scale(Vec3::new(width, span.length().max(0.05), width))
}

pub(super) fn animate(
    time: Res<Time>,
    state: Option<Res<State<GameState>>>,
    assets: Res<ElephantAssets>,
    models: Query<(&ElephantModel, &ChildOf)>,
    elephants: Query<(&Elephant, &TowerStats, &Transform)>,
    fruits: Query<(&Fruit, &Transform)>,
    mut poses: Query<&mut Transform, (Without<Elephant>, Without<Fruit>)>,
    mut visibility: Query<&mut Visibility>,
    mut fills: Query<&mut MeshMaterial2d<ColorMaterial>>,
) {
    let playing = state.is_none_or(|value| *value.get() == GameState::Playing);
    for (model, parent) in &models {
        let t = time.elapsed_secs() + parent.parent().index_u32() as f32 * 0.41;
        let mut yaw = IDLE_YAW + (t * 0.83).sin() * 0.07;
        let mut stomp = None;
        let mut tusk = None;
        let mut grip = None;
        let mut reaching = None;
        if playing && let Ok((elephant, stats, parent_tf)) = elephants.get(parent.parent()) {
            let f = elephant.facing;
            yaw = f.x.atan2(-f.y / VIEW_TILT.sin());
            let origin = parent_tf.translation.truncate();
            stomp = match elephant.strike {
                Strike::Stomp { center, elapsed } => Some((center, elapsed, stats.splash)),
                _ => None,
            };
            tusk = match elephant.strike {
                Strike::Tusk { aim, elapsed, .. } => Some((aim, elapsed)),
                _ => None,
            };
            match elephant.trunk {
                Trunk::Idle => {}
                Trunk::Reach { target, elapsed } => {
                    reaching = fruits.get(target).ok().map(|(_, tf)| {
                        (
                            tf.translation.truncate() - origin,
                            (elapsed / GRAB_TIME).clamp(0.0, 1.0),
                        )
                    });
                }
                Trunk::Eat { target, .. } => {
                    grip = fruits
                        .get(target)
                        .ok()
                        .filter(|(fruit, _)| fruit.hp > 0.0)
                        .map(|(fruit, tf)| {
                            (
                                tf.translation.truncate() - origin,
                                fruit.kind.stats().radius * tf.scale.x,
                            )
                        });
                }
            }
        }

        let facing = {
            let mut tf = poses.get_mut(model.body).unwrap();
            tf.rotation = tf
                .rotation
                .slerp(view_rotation(yaw), (time.delta_secs() * 18.0).min(1.0));
            tf.rotation
        };
        let mut head = Transform::from_translation(HEAD_HOME + Vec3::Y * ((t * 2.1).sin() * 0.52));
        if let Some((aim, elapsed)) = tusk {
            let lunge = strike_weight(elapsed, TUSK_HIT, TUSK_END);
            head.rotation = Quat::from_rotation_x(lunge * 0.21);
            let tip = head.transform_point(Vec3::new(0.0, -4.2, 27.0));
            let correction = (aim - (facing * tip).truncate()).clamp_length_max(34.0);
            head.translation += facing.inverse() * (correction * lunge).extend(0.0);
        }
        let mut foot = STOMP_FOOT;
        if let Some((center, elapsed, _)) = stomp {
            let plant = strike_weight(elapsed, STOMP_HIT, STOMP_END);
            let rest_contact = (facing * (STOMP_FOOT - Vec3::Y * 3.85)).truncate();
            let lift = if elapsed < STOMP_HIT {
                (std::f32::consts::PI * elapsed / STOMP_HIT).sin() * 18.0
            } else {
                0.0
            };
            foot +=
                facing.inverse() * ((center - rest_contact) * plant + Vec2::Y * lift).extend(0.0);
            head.rotation = Quat::from_rotation_x(-0.15 * lift / 18.0 + 0.18 * plant);
        }
        *poses.get_mut(model.head).unwrap() = head;
        poses.get_mut(model.front_foot).unwrap().translation = foot;
        *poses.get_mut(model.front_leg).unwrap() = connector(foot, STOMP_SHOULDER, 6.9);
        let blink = ((t.rem_euclid(4.2) - 0.08).abs() * 18.0).clamp(0.14, 1.0);
        for (index, (&ear, &eye)) in model.ears.iter().zip(&model.eyes).enumerate() {
            let side = if index == 0 { -1.0 } else { 1.0 };
            poses.get_mut(ear).unwrap().rotation =
                Quat::from_rotation_y(side * (0.32 + (t * 2.1).sin() * 0.095));
            poses.get_mut(eye).unwrap().scale.y = blink;
        }

        let start = facing * head.transform_point(TRUNK_BASE);
        let idle_tip = facing * head.transform_point(Vec3::new((t * 2.0).sin() * 3.5, -20.0, 24.0));
        let mut tip = idle_tip;
        let mut coil = None;
        if let Some((target, progress)) = reaching {
            tip = idle_tip.lerp(
                target.extend(12.0),
                progress * progress * (3.0 - 2.0 * progress),
            );
        }
        if let Some((center, radius)) = grip {
            let radius = radius + 2.5;
            let near = (start.truncate() - center)
                .try_normalize()
                .unwrap_or(Vec2::Y);
            // The arc curls past the far side of the fruit, leaving its center visible.
            let coil_start = Vec2::from_angle(-0.50).rotate(near);
            tip = (center + coil_start * radius).extend(11.0);
            coil = Some((center, coil_start, radius));
        }
        let guide = start.lerp(tip, 0.55) - Vec3::Y * if grip.is_some() { 7.0 } else { 11.0 };
        let mut previous = start;
        for (index, segment) in model.trunk.iter().enumerate() {
            let s = (index + 1) as f32 / SHAFT_PIECES as f32;
            let point = start.lerp(guide, s).lerp(guide.lerp(tip, s), s);
            place_segment(
                segment,
                previous,
                point,
                5.7 - 2.7 * s,
                &mut poses,
                &mut visibility,
            );
            previous = point;
        }
        for (index, segment) in model.curl.iter().enumerate() {
            if let Some((center, direction, radius)) = coil {
                let s = (index + 1) as f32 / CURL_PIECES as f32;
                let axis = Vec2::from_angle(4.95 * s).rotate(direction);
                let point = (center + axis * radius).extend(11.0 + 4.0 * s);
                place_segment(
                    segment,
                    previous,
                    point,
                    3.0 - 1.2 * s,
                    &mut poses,
                    &mut visibility,
                );
                previous = point;
            } else {
                set_visible(&mut visibility, segment.shaft, false);
                set_visible(&mut visibility, segment.end, false);
            }
        }

        update_stomp(
            stomp,
            model,
            &assets,
            &mut poses,
            &mut visibility,
            &mut fills,
        );
    }
}

fn strike_weight(elapsed: f32, impact: f32, end: f32) -> f32 {
    if elapsed < impact {
        let progress = elapsed / impact;
        progress * progress
    } else {
        ((end - elapsed) / (end - impact)).powi(2)
    }
}

fn place_segment(
    segment: &Segment,
    start: Vec3,
    end: Vec3,
    width: f32,
    poses: &mut Query<&mut Transform, (Without<Elephant>, Without<Fruit>)>,
    visibility: &mut Query<&mut Visibility>,
) {
    *poses.get_mut(segment.shaft).unwrap() = connector(start, end, width);
    *poses.get_mut(segment.end).unwrap() =
        Transform::from_translation(end).with_scale(Vec3::splat(width * 0.90));
    set_visible(visibility, segment.shaft, true);
    set_visible(visibility, segment.end, true);
}

fn set_visible(visibility: &mut Query<&mut Visibility>, entity: Entity, shown: bool) {
    let mut value = visibility.get_mut(entity).unwrap();
    let next = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *value != next {
        *value = next;
    }
}

fn update_stomp(
    stomp: Option<(Vec2, f32, f32)>,
    model: &ElephantModel,
    assets: &ElephantAssets,
    poses: &mut Query<&mut Transform, (Without<Elephant>, Without<Fruit>)>,
    visibility: &mut Query<&mut Visibility>,
    fills: &mut Query<&mut MeshMaterial2d<ColorMaterial>>,
) {
    let Some((center, elapsed, radius)) = stomp else {
        for entity in model.ground {
            set_visible(visibility, entity, false);
        }
        return;
    };
    let age = elapsed - STOMP_HIT;
    let flash = (0.0..0.13).contains(&age);
    let wave = (age / 0.29).clamp(0.0, 1.0);
    let fill = if flash {
        &assets.impact
    } else {
        &assets.windup
    };
    let mut paint = fills.get_mut(model.ground[0]).unwrap();
    if paint.0 != *fill {
        paint.0 = fill.clone();
    }

    for (index, (size, visible)) in [
        (radius, age < 0.13),
        (radius, true),
        (radius * (0.20 + 0.80 * wave), age >= 0.0),
        (radius * (0.12 + 0.72 * wave), age >= 0.07),
    ]
    .into_iter()
    .enumerate()
    {
        let entity = model.ground[index];
        *poses.get_mut(entity).unwrap() =
            Transform::from_translation(center.extend(-1.33 + index as f32 * 0.12))
                .with_scale(Vec3::splat(size));
        set_visible(visibility, entity, visible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AnimalKind, FruitKind};

    #[test]
    fn stomp_foot_meets_the_wave_center_while_the_trunk_wraps_the_fruit() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<ColorMaterial>>()
            .add_systems(PreStartup, prepare_assets)
            .add_systems(
                Startup,
                |mut commands: Commands, assets: Res<ElephantAssets>| {
                    let fruit_pos = Vec2::new(44.0, -16.0);
                    let fruit = commands
                        .spawn((
                            Fruit {
                                kind: FruitKind::Apple,
                                hp: 18.0,
                                next: 1,
                                progress: 10.0,
                                slow: None,
                                poison: None,
                                pull: None,
                                meal: None,
                                constricted_by: None,
                                nest: None,
                                giraffe_pulls: Vec::new(),
                            },
                            Transform::from_translation(fruit_pos.extend(3.0)),
                        ))
                        .id();
                    let elephant = Elephant {
                        strike: Strike::Stomp {
                            center: Vec2::new(37.0, -8.0),
                            elapsed: STOMP_HIT,
                        },
                        trunk: Trunk::Eat {
                            target: fruit,
                            elapsed: 0.6,
                            duration: 3.0,
                        },
                        ..default()
                    };
                    let tower = commands
                        .spawn((
                            elephant,
                            AnimalKind::Elephant.info().base,
                            Transform::from_xyz(0.0, 0.0, 2.0),
                            Visibility::Inherited,
                        ))
                        .id();
                    spawn_model(&mut commands, &assets, tower);
                },
            )
            .add_systems(Update, animate);
        app.update();
        let world = app.world_mut();
        let model = world.query::<&ElephantModel>().single(world).unwrap();
        let body = world.get::<Transform>(model.body).unwrap();
        let foot = world.get::<Transform>(model.front_foot).unwrap();
        let ring = world.get::<Transform>(model.ground[1]).unwrap();
        let contact = body.transform_point(foot.translation - Vec3::Y * 3.85);
        assert!(contact.truncate().distance(ring.translation.truncate()) < 0.01);
        assert_eq!(ring.scale.x, 72.0);
        assert_eq!(
            *world.get::<Visibility>(model.ground[1]).unwrap(),
            Visibility::Inherited
        );
        for segment in &model.curl {
            assert_eq!(
                *world.get::<Visibility>(segment.end).unwrap(),
                Visibility::Inherited
            );
            let coil = world
                .get::<Transform>(segment.end)
                .unwrap()
                .translation
                .truncate();
            assert!((coil.distance(Vec2::new(44.0, -16.0)) - 18.5).abs() < 0.01);
        }
    }
}
