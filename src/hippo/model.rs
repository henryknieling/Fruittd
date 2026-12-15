use bevy::prelude::*;

use super::{BIG_BITE_RADIUS, BITES, Hippo};
use crate::{
    GameState,
    config::TowerStats,
    economy::RumpRig,
    tower_models::{joint, mesh},
};

const VIEW_TILT: f32 = 0.68;
const TORSO_HOME: Vec3 = Vec3::new(0.0, 0.0, -6.0);
const HEAD_HOME: Vec3 = Vec3::new(0.0, 8.6, 22.0);
const MUZZLE_HOME: Vec3 = Vec3::new(0.0, -3.2, 4.0);
const TOOTH_CONTACT: Vec3 = Vec3::new(0.0, -3.1, 16.3);
const IDLE_YAW: f32 = 0.93;

#[derive(Resource)]
pub struct HippoAssets {
    sphere: Handle<Mesh>,
    skin: Handle<StandardMaterial>,
    cheeks: Handle<StandardMaterial>,
    belly: Handle<StandardMaterial>,
    foot: Handle<StandardMaterial>,
    ear: Handle<StandardMaterial>,
    mouth: Handle<StandardMaterial>,
    tooth: Handle<StandardMaterial>,
    eye: Handle<StandardMaterial>,
    shadow: Handle<StandardMaterial>,
    bite_fill_mesh: Handle<Mesh>,
    bite_ring_mesh: Handle<Mesh>,
    bite_warning: Handle<ColorMaterial>,
    bite_flash: Handle<ColorMaterial>,
    bite_outline: Handle<ColorMaterial>,
}

#[derive(Component)]
pub(super) struct HippoModel {
    body: Entity,
    torso: Entity,
    front_legs: Entity,
    head: Entity,
    muzzle: Entity,
    jaw: Entity,
    eyes: [Entity; 2],
    bite_fill: Entity,
    bite_outline: Entity,
    bite_pulse: Entity,
}

pub(super) fn prepare_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut colors: ResMut<Assets<ColorMaterial>>,
) {
    let shadow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.11, 0.15, 0.10, 0.26),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let mut solid = |r, g, b, roughness| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: roughness,
            ..default()
        })
    };
    commands.insert_resource(HippoAssets {
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(24, 16)),
        skin: solid(0.42, 0.48, 0.66, 0.80),
        cheeks: solid(0.56, 0.59, 0.74, 0.74),
        belly: solid(0.66, 0.66, 0.76, 0.84),
        foot: solid(0.29, 0.34, 0.46, 0.83),
        ear: solid(0.73, 0.51, 0.61, 0.82),
        mouth: solid(0.24, 0.12, 0.20, 0.82),
        tooth: solid(0.99, 0.91, 0.76, 0.67),
        eye: solid(0.12, 0.09, 0.11, 0.40),
        shadow,
        bite_fill_mesh: meshes.add(Circle::new(BIG_BITE_RADIUS)),
        bite_ring_mesh: meshes.add(Annulus::new(BIG_BITE_RADIUS - 3.0, BIG_BITE_RADIUS)),
        bite_warning: colors.add(Color::srgba(1.0, 0.64, 0.28, 0.33)),
        bite_flash: colors.add(Color::srgba(1.0, 0.80, 0.42, 0.61)),
        bite_outline: colors.add(Color::srgba(1.0, 0.93, 0.66, 0.92)),
    });
}

pub fn spawn_model(commands: &mut Commands, assets: &HippoAssets, parent: Entity) -> Entity {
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
        [0.0, -11.0, -27.0],
        [28.0, 14.0, 0.5],
    );
    let rig = joint(commands, root, Transform::IDENTITY);
    let body = joint(
        commands,
        rig,
        Transform::from_rotation(
            Quat::from_rotation_x(VIEW_TILT) * Quat::from_rotation_y(IDLE_YAW),
        ),
    );
    commands.entity(rig).insert(RumpRig::forward_z(
        parent,
        body,
        Vec3::new(0.0, -14.0, 12.0),
        Vec3::new(0.0, -0.5, -28.0),
        0.43,
    ));
    let front_legs = joint(commands, body, Transform::default());
    for (leg_parent, x, z) in [
        (body, -12.5, -12.5),
        (body, 12.5, -14.5),
        (front_legs, -12.5, 10.0),
        (front_legs, 12.5, 12.0),
    ] {
        ball(
            commands,
            leg_parent,
            &assets.skin,
            [x, -7.0, z],
            [6.5, 7.9, 6.4],
        );
        ball(
            commands,
            leg_parent,
            &assets.foot,
            [x, -12.9, z + 1.0],
            [6.6, 3.0, 6.7],
        );
        for toe in [-2.4, 0.0, 2.4] {
            ball(
                commands,
                leg_parent,
                &assets.belly,
                [x + toe, -13.0, z + 6.8],
                [0.92, 0.89, 0.82],
            );
        }
    }
    let torso = joint(commands, body, Transform::from_translation(TORSO_HOME));
    ball(
        commands,
        torso,
        &assets.skin,
        [0.0, 2.0, 0.8],
        [22.0, 15.4, 24.0],
    );
    ball(
        commands,
        torso,
        &assets.belly,
        [0.0, -5.4, 6.5],
        [19.5, 8.3, 20.0],
    );
    ball(
        commands,
        torso,
        &assets.skin,
        [0.0, 4.1, 13.0],
        [17.6, 13.1, 17.0],
    );
    ball(
        commands,
        body,
        &assets.skin,
        [0.0, 1.4, -26.0],
        [2.4, 2.1, 4.7],
    );
    ball(
        commands,
        body,
        &assets.foot,
        [0.0, 0.6, -29.8],
        [2.1, 1.6, 1.8],
    );

    let head = joint(commands, torso, Transform::from_translation(HEAD_HOME));
    ball(
        commands,
        head,
        &assets.skin,
        [0.0, 0.2, 0.0],
        [15.1, 9.6, 13.0],
    );
    let eyes = [-1.0, 1.0].map(|side| {
        ball(
            commands,
            head,
            &assets.skin,
            [side * 10.7, 8.1, -5.2],
            [3.55, 3.9, 2.85],
        );
        ball(
            commands,
            head,
            &assets.ear,
            [side * 11.0, 8.65, -3.35],
            [1.95, 2.35, 1.15],
        );
        ball(
            commands,
            head,
            &assets.cheeks,
            [side * 8.8, 5.0, 5.3],
            [3.8, 3.7, 3.35],
        );
        let eye = joint(commands, head, Transform::from_xyz(side * 9.7, 5.55, 7.85));
        ball(
            commands,
            eye,
            &assets.eye,
            [0.0, 0.0, 0.0],
            [1.9, 1.72, 1.20],
        );
        ball(
            commands,
            eye,
            &assets.tooth,
            [0.40, 0.48, 0.93],
            [0.52, 0.50, 0.40],
        );
        eye
    });

    let muzzle = joint(commands, head, Transform::from_translation(MUZZLE_HOME));
    ball(
        commands,
        muzzle,
        &assets.cheeks,
        [0.0, 1.85, 7.8],
        [16.4, 5.8, 10.6],
    );
    ball(
        commands,
        muzzle,
        &assets.mouth,
        [0.0, -2.3, 8.7],
        [14.2, 1.75, 9.1],
    );
    for side in [-1.0, 1.0] {
        ball(
            commands,
            muzzle,
            &assets.foot,
            [side * 7.3, 5.0, 15.0],
            [2.35, 1.24, 1.48],
        );
    }
    let jaw = joint(commands, muzzle, Transform::from_xyz(0.0, -3.9, 1.0));
    ball(
        commands,
        jaw,
        &assets.belly,
        [0.0, -0.85, 7.7],
        [14.65, 3.75, 9.8],
    );
    ball(
        commands,
        jaw,
        &assets.mouth,
        [0.0, 1.2, 8.2],
        [12.2, 1.5, 8.0],
    );
    ball(
        commands,
        jaw,
        &assets.ear,
        [0.0, 2.1, 10.6],
        [5.4, 0.9, 4.8],
    );
    for side in [-1.0, 1.0] {
        ball(
            commands,
            jaw,
            &assets.tooth,
            [side * 7.4, 2.0, 12.1],
            [1.55, 2.85, 1.65],
        );
        ball(
            commands,
            jaw,
            &assets.tooth,
            [side * 2.4, 1.5, 15.3],
            [1.23, 1.5, 1.45],
        );
    }

    let mut effect = |mesh: &Handle<Mesh>, material: &Handle<ColorMaterial>| {
        commands
            .spawn((
                Mesh2d(mesh.clone()),
                MeshMaterial2d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id()
    };
    let bite_fill = effect(&assets.bite_fill_mesh, &assets.bite_warning);
    let bite_outline = effect(&assets.bite_ring_mesh, &assets.bite_outline);
    let bite_pulse = effect(&assets.bite_ring_mesh, &assets.bite_outline);

    commands.entity(root).insert(HippoModel {
        body,
        torso,
        front_legs,
        head,
        muzzle,
        jaw,
        eyes,
        bite_fill,
        bite_outline,
        bite_pulse,
    });
    root
}

pub(super) fn animate(
    time: Res<Time>,
    state: Option<Res<State<GameState>>>,
    assets: Res<HippoAssets>,
    models: Query<(&HippoModel, &ChildOf)>,
    hippos: Query<(&Hippo, &TowerStats)>,
    mut parts: Query<&mut Transform>,
    mut visibility: Query<&mut Visibility>,
    mut fills: Query<&mut MeshMaterial2d<ColorMaterial>>,
) {
    let playing = state.is_none_or(|state| *state.get() == GameState::Playing);
    for (model, parent) in &models {
        let t = time.elapsed_secs() + parent.parent().index_u32() as f32 * 0.53;
        let mut yaw = IDLE_YAW + (t * 0.9).sin() * 0.08;
        let mut opening = 0.0;
        let mut swell = 0.0;
        let mut snap = 0.0;
        let mut aim = Vec2::ZERO;
        let mut big_impact = None;
        if playing && let Ok((hippo, stats)) = hippos.get(parent.parent()) {
            let f = hippo.facing;
            yaw = f.x.atan2(-f.y / VIEW_TILT.sin());
            if let Some(combo) = hippo.combo
                && let Some(bite) = BITES
                    .iter()
                    .find(|bite| (bite.start..bite.end).contains(&combo.elapsed))
            {
                if combo.elapsed < bite.impact {
                    let windup = (combo.elapsed - bite.start) / (bite.impact - bite.start);
                    let gape = if windup < 0.77 {
                        (windup / 0.77 * std::f32::consts::FRAC_PI_2).sin()
                    } else {
                        (1.0 - windup) / 0.23
                    };
                    opening = gape * if bite.big { 0.96 } else { 0.56 };
                    swell = if bite.big { windup.min(0.8) / 0.8 } else { 0.0 };
                    snap = windup.powi(2);
                } else {
                    let follow = 1.0 - (combo.elapsed - bite.impact) / (bite.end - bite.impact);
                    swell = if bite.big { follow } else { 0.0 };
                    snap = follow.powf(1.6);
                }
                if bite.big {
                    aim = combo.big_bite_center(stats.range);
                    big_impact = Some((aim, combo.elapsed - bite.impact));
                } else {
                    aim = combo.aim.clamp_length_max(67.0);
                    snap *= 0.82;
                }
            }
        }

        let desired = Quat::from_rotation_x(VIEW_TILT) * Quat::from_rotation_y(yaw);
        let facing = {
            let mut body = parts.get_mut(model.body).unwrap();
            body.rotation = body
                .rotation
                .slerp(desired, (time.delta_secs() * 20.0).clamp(0.0, 1.0));
            body.rotation
        };
        let torso_rotation = Quat::from_rotation_x(snap * 0.24 + opening * 0.05);
        let torso_home = TORSO_HOME + Vec3::new(0.0, -snap * 1.3, snap * 7.0);
        let head_rotation = Quat::from_rotation_x(opening * -0.22 + snap * 0.14);
        let head_home = HEAD_HOME + Vec3::Y * ((t * 2.4).sin() * 0.55 + opening * 2.4);
        let muzzle_scale = Vec3::new(1.0 + 0.28 * swell, 1.0 + 0.14 * swell, 1.0 + 0.21 * swell);
        let tooth_in_head = MUZZLE_HOME + TOOTH_CONTACT * muzzle_scale;
        let tooth_in_body =
            torso_home + torso_rotation * (head_home + head_rotation * tooth_in_head);
        let correction =
            facing.inverse() * ((aim - (facing * tooth_in_body).truncate()) * snap).extend(0.0);
        *parts.get_mut(model.torso).unwrap() =
            Transform::from_translation(torso_home + correction * 0.57)
                .with_rotation(torso_rotation);
        *parts.get_mut(model.head).unwrap() =
            Transform::from_translation(head_home + torso_rotation.inverse() * correction * 0.43)
                .with_rotation(head_rotation);
        parts.get_mut(model.front_legs).unwrap().translation =
            Vec3::new(0.0, -0.5 * snap, 3.8 * snap) + correction * 0.27;
        parts.get_mut(model.muzzle).unwrap().scale = muzzle_scale;
        parts.get_mut(model.jaw).unwrap().rotation = Quat::from_rotation_x(opening);
        let blink = ((t.rem_euclid(4.5) - 0.09).abs() * 17.0).clamp(0.12, 1.0);
        for eye in model.eyes {
            parts.get_mut(eye).unwrap().scale.y = blink;
        }

        let (center, flash_age) = big_impact.unwrap_or_default();
        let preview = big_impact.is_some() && flash_age < 0.0;
        let flash = big_impact.is_some() && (0.0..0.12).contains(&flash_age);
        let pulse = big_impact.is_some() && (0.0..0.22).contains(&flash_age);
        fills.get_mut(model.bite_fill).unwrap().0 = if flash {
            assets.bite_flash.clone()
        } else {
            assets.bite_warning.clone()
        };
        for (entity, z, scale, visible) in [
            (model.bite_fill, -1.32, 1.0, preview || flash),
            (model.bite_outline, -0.86, 1.0, preview || pulse),
            (
                model.bite_pulse,
                -0.84,
                0.48 + 0.52 * (flash_age / 0.22).clamp(0.0, 1.0),
                pulse,
            ),
        ] {
            let mut effect = parts.get_mut(entity).unwrap();
            effect.translation = center.extend(z);
            effect.scale = Vec3::splat(scale);
            *visibility.get_mut(entity).unwrap() = if visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AnimalKind;
    use crate::hippo::Combo;

    #[test]
    fn the_jaw_opens_for_all_three_bites_and_the_muzzle_grows_for_the_finisher() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<ColorMaterial>>()
            .add_systems(PreStartup, prepare_assets)
            .add_systems(
                Startup,
                |mut commands: Commands, assets: Res<HippoAssets>| {
                    let tower = commands
                        .spawn((
                            Hippo::default(),
                            AnimalKind::Hippo.info().base,
                            Transform::default(),
                            Visibility::Inherited,
                        ))
                        .id();
                    spawn_model(&mut commands, &assets, tower);
                },
            )
            .add_systems(Update, animate);
        app.update();

        let world = app.world_mut();
        let tower = world
            .query_filtered::<Entity, With<Hippo>>()
            .single(world)
            .unwrap();
        let model = world.query::<&HippoModel>().single(world).unwrap();
        let (jaw, muzzle, body, torso, head, fill, outline, pulse) = (
            model.jaw,
            model.muzzle,
            model.body,
            model.torso,
            model.head,
            model.bite_fill,
            model.bite_outline,
            model.bite_pulse,
        );
        let aim = Vec2::new(-48.0, 22.0);
        let mut openings = Vec::new();
        for bite in BITES {
            let elapsed = bite.start + (bite.impact - bite.start) * 0.75;
            app.world_mut().get_mut::<Hippo>(tower).unwrap().combo = Some(Combo {
                elapsed,
                target: None,
                aim,
                locked_bite: None,
            });
            app.update();
            let jaw = app.world().get::<Transform>(jaw).unwrap();
            let muzzle = app.world().get::<Transform>(muzzle).unwrap();
            openings.push(jaw.rotation.angle_between(Quat::IDENTITY));
            if bite.big {
                assert!(muzzle.scale.x > 1.2 && muzzle.scale.z > 1.15);
                assert_eq!(
                    *app.world().get::<Visibility>(fill).unwrap(),
                    Visibility::Inherited
                );
                assert_eq!(
                    app.world()
                        .get::<Transform>(outline)
                        .unwrap()
                        .translation
                        .truncate(),
                    aim
                );
            } else {
                assert_eq!(muzzle.scale, Vec3::ONE);
            }
        }
        assert!(openings[0] > 0.48 && openings[1] > 0.48 && openings[2] > 0.85);

        app.world_mut().get_mut::<Hippo>(tower).unwrap().combo = Some(Combo {
            elapsed: BITES[2].impact,
            target: None,
            aim,
            locked_bite: Some(aim),
        });
        app.update();
        let tf = |entity| app.world().get::<Transform>(entity).unwrap();
        let mouth =
            tf(body).transform_point(tf(torso).transform_point(
                tf(head).transform_point(tf(muzzle).transform_point(TOOTH_CONTACT)),
            ));
        assert!(mouth.truncate().distance(aim) < 0.01);
        assert_eq!(
            *app.world().get::<Visibility>(pulse).unwrap(),
            Visibility::Inherited
        );
    }
}
