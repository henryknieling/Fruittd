use bevy::prelude::*;

use super::{Action, BITE_END, BITE_HIT, RELEASE_TIME, Snake, WRAP_TIME};
use crate::{
    GameState,
    tower_models::{joint, mesh},
};

const PIECES: usize = 25;
const SNOUT: f32 = 12.5;

#[derive(Resource)]
pub struct SnakeAssets {
    sphere: Handle<Mesh>,
    tube: Handle<Mesh>,
    scales: Handle<StandardMaterial>,
    saddle: Handle<StandardMaterial>,
    chin: Handle<StandardMaterial>,
    eye: Handle<StandardMaterial>,
    pupil: Handle<StandardMaterial>,
    cream: Handle<StandardMaterial>,
    shade: Handle<StandardMaterial>,
}

struct BodyPiece {
    segment: Entity,
    joint: Entity,
    pattern: Option<Entity>,
}

#[derive(Component)]
pub(super) struct SnakeModel {
    body: [BodyPiece; PIECES],
    head: Entity,
    jaw: Entity,
    pupils: [Entity; 2],
}

pub(super) fn prepare_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shade = materials.add(StandardMaterial {
        base_color: Color::srgba(0.10, 0.16, 0.07, 0.25),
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
    commands.insert_resource(SnakeAssets {
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(24, 16)),
        tube: meshes.add(Cylinder::new(1.0, 1.0)),
        scales: surface(0.42, 0.61, 0.25, 0.69),
        saddle: surface(0.20, 0.39, 0.16, 0.75),
        chin: surface(0.73, 0.75, 0.42, 0.77),
        eye: surface(1.0, 0.69, 0.26, 0.46),
        pupil: surface(0.15, 0.12, 0.073, 0.42),
        cream: surface(1.0, 0.93, 0.69, 0.46),
        shade,
    });
}

pub fn spawn_model(commands: &mut Commands, assets: &SnakeAssets, parent: Entity) -> Entity {
    let root = joint(commands, parent, Transform::default());
    let ball = |commands: &mut Commands, parent, material, pos, size| {
        mesh(
            commands,
            parent,
            &assets.sphere,
            material,
            Transform::from_translation(Vec3::from_array(pos)).with_scale(Vec3::from_array(size)),
        )
    };
    ball(
        commands,
        root,
        &assets.shade,
        [0.0, -6.0, -28.0],
        [27.0, 14.0, 0.5],
    );

    let body = std::array::from_fn(|i| BodyPiece {
        segment: mesh(
            commands,
            root,
            &assets.tube,
            &assets.scales,
            Transform::default(),
        ),
        joint: mesh(
            commands,
            root,
            &assets.sphere,
            &assets.scales,
            Transform::default(),
        ),
        pattern: (i % 3 == 2).then(|| {
            mesh(
                commands,
                root,
                &assets.sphere,
                &assets.saddle,
                Transform::default(),
            )
        }),
    });

    let head = joint(commands, root, Transform::default());
    ball(
        commands,
        head,
        &assets.scales,
        [0.0, 0.0, 0.0],
        [10.6, 8.6, 6.05],
    );
    ball(
        commands,
        head,
        &assets.scales,
        [7.6, 0.0, -0.75],
        [6.8, 6.25, 4.65],
    );
    ball(
        commands,
        head,
        &assets.saddle,
        [-3.6, 0.0, 4.8],
        [5.0, 2.4, 1.25],
    );
    let jaw = joint(commands, head, Transform::from_xyz(-4.3, 0.0, -2.0));
    ball(
        commands,
        jaw,
        &assets.chin,
        [8.6, 0.0, -1.9],
        [9.3, 6.15, 2.4],
    );
    let pupils = [-1.0, 1.0].map(|side| {
        ball(
            commands,
            head,
            &assets.saddle,
            [1.4, side * 5.46, 2.15],
            [5.05, 2.75, 3.2],
        );
        ball(
            commands,
            head,
            &assets.eye,
            [3.15, side * 5.83, 4.31],
            [2.70, 2.28, 1.35],
        );
        let pupil = joint(commands, head, Transform::from_xyz(3.66, side * 5.85, 5.43));
        ball(commands, pupil, &assets.pupil, [0.0; 3], [0.85, 1.95, 0.58]);
        ball(
            commands,
            pupil,
            &assets.cream,
            [0.32, 0.52, 0.56],
            [0.40, 0.43, 0.27],
        );
        ball(
            commands,
            head,
            &assets.pupil,
            [10.84, side * 2.42, 3.17],
            [0.75, 0.57, 0.37],
        );
        ball(
            commands,
            head,
            &assets.cream,
            [8.0, side * 4.6, -2.7],
            [1.04, 0.96, 2.25],
        );
        pupil
    });
    commands.entity(root).insert(SnakeModel {
        body,
        head,
        jaw,
        pupils,
    });
    root
}

fn idle_point(u: f32, facing: Vec2, time: f32) -> Vec3 {
    let angle = -2.86 + u * std::f32::consts::TAU * 1.35;
    let curl = Vec2::from_angle(angle) * (25.0 - 13.0 * u);
    let loop_point = Vec3::new(curl.x, curl.y * 0.62 - 3.0, 4.8 + 5.5 * u);
    let raised = (facing * 12.0 + Vec2::Y * (12.0 + (time * 2.37).sin() * 1.1)).extend(18.5);
    loop_point.lerp(raised, smooth(((u - 0.75) / 0.25).clamp(0.0, 1.0)))
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn bite_head(aim: Vec2, facing: Vec2, elapsed: f32, rest: Vec3) -> (Vec3, f32) {
    let windup = 0.095;
    let pulled_back = rest - facing.extend(0.0) * 9.0 + Vec3::Y * 5.0;
    let impact = (aim - facing * SNOUT).extend(11.0);
    if elapsed < windup {
        let t = smooth(elapsed / windup);
        (rest.lerp(pulled_back, t), t * 0.29)
    } else if elapsed < BITE_HIT {
        let t = smooth((elapsed - windup) / (BITE_HIT - windup));
        (pulled_back.lerp(impact, t), (1.0 - t) * 0.58)
    } else {
        let t = smooth(((elapsed - BITE_HIT) / (BITE_END - BITE_HIT)).clamp(0.0, 1.0));
        (impact.lerp(rest, t), 0.0)
    }
}

fn grip_point(center: Vec2, radius: f32, facing: Vec2, u: f32) -> Vec3 {
    let direction = Vec2::from_angle(u * 5.72).rotate(-facing);
    (center + direction * radius).extend(7.5 + 6.0 * u)
}

fn bridge(start: Vec3, end: Vec3, bow: Vec2, u: f32) -> Vec3 {
    let middle = (start + end) / 2.0 + bow.extend(2.0);
    start.lerp(middle, u).lerp(middle.lerp(end, u), u)
}

pub(super) fn animate(
    time: Res<Time>,
    state: Option<Res<State<GameState>>>,
    models: Query<(&SnakeModel, &ChildOf)>,
    snakes: Query<&Snake>,
    mut poses: Query<&mut Transform>,
) {
    let playing = state.is_none_or(|value| *value.get() == GameState::Playing);
    for (model, parent) in &models {
        let time = time.elapsed_secs() + parent.parent().index_u32() as f32 * 0.41;
        let (facing, action) = if playing && let Ok(snake) = snakes.get(parent.parent()) {
            (snake.facing, snake.action)
        } else {
            (Vec2::new(0.94, -0.342), Action::Idle)
        };
        let rest = idle_point(1.0, facing, time);
        let grip = match action {
            Action::Wrap {
                aim,
                radius,
                elapsed,
                ..
            } => Some((aim, radius + 5.4, smooth(elapsed / WRAP_TIME))),
            Action::Squeeze {
                aim,
                radius,
                elapsed,
                ..
            } => Some((aim, radius + 4.85 + (elapsed * 10.0).cos() * 0.75, 1.0)),
            Action::Release {
                aim,
                radius,
                elapsed,
            } => Some((aim, radius + 5.4, 1.0 - smooth(elapsed / RELEASE_TIME))),
            _ => None,
        };
        let (bite, gape) = match action {
            Action::Bite { aim, elapsed, .. } => {
                let (head, gape) = bite_head(aim, facing, elapsed, rest);
                (Some((head, elapsed)), gape)
            }
            _ => (None, 0.0),
        };
        let sample = |u: f32| {
            let idle = idle_point(u, facing, time);
            if let Some((aim, radius, fraction)) = grip {
                let pivot = idle_point(0.24, facing, time);
                let extended = if u <= 0.24 {
                    idle
                } else if u < 0.51 {
                    bridge(
                        pivot,
                        grip_point(aim, radius, facing, 0.0),
                        facing.perp() * 10.0,
                        (u - 0.24) / 0.27,
                    )
                } else {
                    grip_point(aim, radius, facing, (u - 0.51) / 0.49)
                };
                idle.lerp(extended, fraction)
            } else if let Some((head, elapsed)) = bite {
                if u <= 0.38 {
                    return idle;
                }
                let base = idle_point(0.38, facing, time);
                let progress = (u - 0.38) / 0.62;
                let weight = (elapsed / 0.075).clamp(0.0, 1.0)
                    * ((BITE_END - elapsed) / 0.11).clamp(0.0, 1.0);
                let deform = bridge(base, head, facing.perp() * 9.0, progress);
                idle.lerp(deform, weight)
            } else {
                idle
            }
        };
        let mut start = sample(0.0);
        for (index, piece) in model.body.iter().enumerate() {
            let u = (index + 1) as f32 / PIECES as f32;
            let end = sample(u);
            let span = end - start;
            let width = 1.28 + 4.25 * u.sqrt();
            let axis = span.try_normalize().unwrap_or(Vec3::Y);
            *poses.get_mut(piece.segment).unwrap() =
                Transform::from_translation((start + end) / 2.0)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis))
                    .with_scale(Vec3::new(width, span.length().max(0.07), width));
            *poses.get_mut(piece.joint).unwrap() =
                Transform::from_translation(end).with_scale(Vec3::splat(width));
            if let Some(pattern) = piece.pattern {
                *poses.get_mut(pattern).unwrap() =
                    Transform::from_translation((start + end) / 2.0 + Vec3::Z * (width * 0.92))
                        .with_rotation(Quat::from_rotation_z(span.truncate().to_angle()))
                        .with_scale(Vec3::new(width * 0.56, width * 0.72, width * 0.18));
            }
            start = end;
        }
        let head = sample(1.0);
        let mut direction = facing;
        if let Some((_, _, fraction)) = grip {
            let tangent = (head - sample(0.96))
                .truncate()
                .try_normalize()
                .unwrap_or(facing);
            direction = facing
                .lerp(tangent, fraction)
                .try_normalize()
                .unwrap_or(facing);
        }
        *poses.get_mut(model.head).unwrap() = Transform::from_translation(head)
            .with_rotation(Quat::from_rotation_z(direction.to_angle()));
        poses.get_mut(model.jaw).unwrap().rotation =
            Quat::from_rotation_y(gape * 0.62) * Quat::from_rotation_z(-gape * 0.36);
        let blink = ((time.rem_euclid(5.1) - 0.08).abs() * 18.0).clamp(0.18, 1.0);
        for eye in model.pupils {
            poses.get_mut(eye).unwrap().scale.y = blink;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn head_recoils_then_reaches_the_bite_point() {
        let rest = Vec3::new(12.0, 12.0, 18.5);
        let target = Vec2::new(87.0, 0.0);
        assert!(bite_head(target, Vec2::X, 0.095, rest).0.x < rest.x);
        let (head, _) = bite_head(target, Vec2::X, BITE_HIT, rest);
        assert_eq!(head.truncate() + Vec2::X * SNOUT, target);
        assert_eq!(bite_head(target, Vec2::X, BITE_END, rest).0, rest);
    }
}
