mod model;

use bevy::{camera::visibility::RenderLayers, prelude::*};

use crate::{
    GameState,
    audio::{PlaySfx, Sfx},
    config::{AnimalKind, FruitKind, TowerStats},
    economy::Digestion,
    enemy::{Fruit, FruitPull, move_fruits},
    map::{Path, PathPoint},
    projectile::kill_fruits,
    tower_models::MODEL_LAYER,
};

pub use model::{GiraffeAssets, HEAD_OFFSET, spawn_model};

pub const SWING_RANGE: f32 = 92.0;
pub const TONGUE_DAMAGE: f32 = 1.0;
const SWING_ANGLE: f32 = 70.0_f32.to_radians();
const SWING_COOLDOWN_RATIO: f32 = 2.4 / 0.9;
const SWING_DURATION: f32 = 0.43;
const SWING_IMPACT: f32 = 0.17;
const TONGUE_SPEED: f32 = 740.0;
const MIN_PULL: f32 = 14.0;
const NIBBLE_RANGE: f32 = 74.0;
const NIBBLE_REACH: f32 = 0.26;
const NIBBLE_LIFT: f32 = 0.32;
const NIBBLE_CHEW: f32 = 1.05;

pub fn swing_cooldown(stats: &TowerStats) -> f32 {
    stats.cooldown * SWING_COOLDOWN_RATIO
}

#[derive(Component, Default)]
pub struct Giraffe {
    tongue_cooldown: f32,
    swing_cooldown: f32,
    nibble_cooldown: f32,
    action: Action,
}

impl Giraffe {
    pub(crate) fn ready_to_drop(&self) -> bool {
        matches!(self.action, Action::Idle)
    }
}

#[derive(Clone, Copy, Default)]
enum Action {
    #[default]
    Idle,
    Extend {
        target: Entity,
        tip: Vec2,
    },
    Pull {
        target: Entity,
    },
    Swing {
        target: Entity,
        direction: Vec2,
        elapsed: f32,
    },
    Nibble {
        target: Entity,
        elapsed: f32,
    },
}

pub struct GiraffePlugin;

impl Plugin for GiraffePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, model::prepare_assets)
            .add_systems(
                Update,
                fight
                    .after(move_fruits)
                    .before(kill_fruits)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                draw_swing.after(fight).run_if(in_state(GameState::Playing)),
            )
            .add_systems(Update, model::animate.after(fight));
    }
}

fn fight(
    mut commands: Commands,
    mut sfx: MessageWriter<PlaySfx>,
    time: Res<Time>,
    path: Res<Path>,
    assets: Res<GiraffeAssets>,
    mut giraffes: Query<(
        Entity,
        &Transform,
        &TowerStats,
        &mut Giraffe,
        Option<&Digestion>,
    )>,
    mut fruits: Query<(Entity, &mut Transform, &mut Fruit), Without<Giraffe>>,
    fruit_meshes: Query<&Mesh2d, With<Fruit>>,
) {
    let dt = time.delta_secs();
    for (entity, transform, stats, mut giraffe, digestion) in &mut giraffes {
        let origin = transform.translation.truncate();
        giraffe.tongue_cooldown = (giraffe.tongue_cooldown - dt).max(0.0);
        giraffe.swing_cooldown = (giraffe.swing_cooldown - dt).max(0.0);
        giraffe.nibble_cooldown = (giraffe.nibble_cooldown - dt).max(0.0);
        if giraffe.ready_to_drop() && digestion.is_some_and(Digestion::busy) {
            continue;
        }

        if let Action::Pull { target } = giraffe.action {
            if fruits.get(target).is_ok_and(|(_, _, fruit)| {
                fruit.hp > 0.0 && fruit.pull.as_ref().is_some_and(|pull| pull.tower == entity)
            }) {
                continue;
            }
            giraffe.action = Action::Idle;
        }

        let close_target = || {
            fruits
                .iter()
                .filter(|(_, tf, fruit)| {
                    fruit.can_be_targeted()
                        && tf.translation.truncate().distance(origin) <= SWING_RANGE
                })
                .max_by(|a, b| a.2.progress.total_cmp(&b.2.progress))
                .map(|(target, tf, _)| (target, tf.translation.truncate()))
        };

        giraffe.action = match giraffe.action {
            Action::Idle => {
                if giraffe.swing_cooldown <= 0.0
                    && let Some((target, pos)) = close_target()
                {
                    giraffe.swing_cooldown = swing_cooldown(stats);
                    Action::Swing {
                        target,
                        direction: (pos - origin).try_normalize().unwrap_or(Vec2::Y),
                        elapsed: 0.0,
                    }
                } else if giraffe.nibble_cooldown <= 0.0
                    && let Some((target, _, _)) = fruits
                        .iter()
                        .filter(|(_, tf, fruit)| {
                            is_snack(fruit)
                                && tf.translation.truncate().distance_squared(origin)
                                    <= NIBBLE_RANGE.powi(2)
                        })
                        .max_by(|a, b| a.2.progress.total_cmp(&b.2.progress))
                {
                    Action::Nibble {
                        target,
                        elapsed: 0.0,
                    }
                } else if giraffe.tongue_cooldown <= 0.0 {
                    let target = fruits
                        .iter()
                        .filter(|(_, tf, fruit)| {
                            tongue_can_hit(
                                fruit,
                                tf.translation.truncate().distance(origin),
                                stats.range,
                            )
                        })
                        .map(|(target, tf, fruit)| {
                            let lands_near = landing_site(
                                &path,
                                entity,
                                origin,
                                tf.translation.truncate(),
                                fruit,
                            )
                            .is_some();
                            (target, lands_near, fruit.progress)
                        })
                        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| a.2.total_cmp(&b.2)));
                    if let Some((target, _, _)) = target {
                        giraffe.tongue_cooldown = stats.cooldown;
                        Action::Extend {
                            target,
                            tip: origin,
                        }
                    } else {
                        Action::Idle
                    }
                } else {
                    Action::Idle
                }
            }
            Action::Extend { target, tip } => {
                let Ok((_, tf, mut fruit)) = fruits.get_mut(target) else {
                    giraffe.action = Action::Idle;
                    continue;
                };
                let pos = tf.translation.truncate();
                if !tongue_can_hit(&fruit, pos.distance(origin), stats.range) {
                    Action::Idle
                } else {
                    let tip = tip.move_towards(pos, TONGUE_SPEED * dt);
                    if tip != pos {
                        Action::Extend { target, tip }
                    } else {
                        sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Giraffe)));
                        fruit.hp -= TONGUE_DAMAGE;
                        if let Some((factor, secs)) = stats.slow {
                            fruit.apply_slow(factor, secs);
                        }
                        if let Some((dps, secs)) = stats.poison {
                            fruit.apply_poison(dps, secs);
                        }
                        if fruit.hp > 0.0
                            && let Some(landing) = landing_site(&path, entity, origin, pos, &fruit)
                        {
                            fruit.giraffe_pulls.push(entity);
                            fruit.pull = Some(FruitPull {
                                tower: entity,
                                landing,
                                speed: stats.projectile_speed,
                            });
                            Action::Pull { target }
                        } else {
                            Action::Idle
                        }
                    }
                }
            }
            Action::Swing {
                mut target,
                mut direction,
                elapsed,
            } => {
                let next = elapsed + dt;
                if elapsed < SWING_IMPACT {
                    let aim = fruits
                        .get(target)
                        .ok()
                        .filter(|(_, tf, fruit)| {
                            fruit.can_be_targeted()
                                && tf.translation.truncate().distance(origin) <= SWING_RANGE
                        })
                        .map(|(_, tf, _)| (target, tf.translation.truncate()))
                        .or_else(close_target);
                    if let Some((entity, pos)) = aim {
                        target = entity;
                        direction = (pos - origin).try_normalize().unwrap_or(direction);
                    }
                    if next >= SWING_IMPACT {
                        sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Giraffe)));
                        for (_, tf, mut fruit) in &mut fruits {
                            if fruit.can_be_targeted()
                                && in_swing(tf.translation.truncate() - origin, direction)
                            {
                                let bonus = if fruit.kind.is_big() {
                                    stats.big_bonus
                                } else {
                                    0.0
                                };
                                fruit.hp -= stats.damage * (1.0 + bonus);
                            }
                        }
                    }
                }
                if next >= SWING_DURATION {
                    Action::Idle
                } else {
                    Action::Swing {
                        target,
                        direction,
                        elapsed: next,
                    }
                }
            }
            Action::Nibble { target, elapsed } => {
                let Ok((_, mut tf, mut fruit)) = fruits.get_mut(target) else {
                    giraffe.action = Action::Idle;
                    continue;
                };
                let next = elapsed + dt;
                if elapsed < NIBBLE_REACH {
                    if !is_snack(&fruit)
                        || tf.translation.truncate().distance_squared(origin)
                            > (NIBBLE_RANGE + 10.0).powi(2)
                    {
                        giraffe.nibble_cooldown = 0.24;
                        giraffe.action = Action::Idle;
                        continue;
                    }
                    if next < NIBBLE_REACH {
                        giraffe.action = Action::Nibble {
                            target,
                            elapsed: next,
                        };
                        continue;
                    }
                    fruit.begin_meal(entity, &tf);
                    if let Ok(mesh) = fruit_meshes.get(target) {
                        commands.entity(target).insert((
                            Mesh3d(mesh.0.clone()),
                            MeshMaterial3d(assets.snack(fruit.kind)),
                            RenderLayers::layer(MODEL_LAYER),
                        ));
                    }
                }
                let Some(meal) = fruit
                    .meal
                    .as_ref()
                    .filter(|meal| meal.owner == entity && fruit.hp > 0.0)
                else {
                    giraffe.action = Action::Idle;
                    continue;
                };
                let offset = meal.anchor - origin;
                let (head, rotation) = model::nibble_pose(offset, next);
                let before = ((elapsed - NIBBLE_REACH - NIBBLE_LIFT) / NIBBLE_CHEW).clamp(0.0, 1.0);
                let after = ((next - NIBBLE_REACH - NIBBLE_LIFT) / NIBBLE_CHEW).clamp(0.0, 1.0);
                let radius = fruit.kind.stats().radius * (1.0 - 0.94 * after);
                tf.translation = transform.translation
                    + head
                    + rotation * (model::NIBBLE_MOUTH + Vec3::X * (radius * 0.56));
                tf.translation.z += 4.0;
                if fruit.chew(&mut tf, before, after) {
                    giraffe.nibble_cooldown = 1.1;
                    Action::Idle
                } else {
                    Action::Nibble {
                        target,
                        elapsed: next,
                    }
                }
            }
            Action::Pull { .. } => unreachable!("active pulls are handled before attacks"),
        };
    }
}

fn is_snack(fruit: &Fruit) -> bool {
    fruit.kind <= FruitKind::Strawberry && fruit.can_be_held()
}

fn tongue_can_hit(fruit: &Fruit, distance: f32, range: f32) -> bool {
    fruit.can_be_held() && distance > SWING_RANGE && distance <= range
}

fn landing_site(
    path: &Path,
    giraffe: Entity,
    origin: Vec2,
    from: Vec2,
    fruit: &Fruit,
) -> Option<PathPoint> {
    if fruit.giraffe_pulls.contains(&giraffe) {
        return None;
    }
    path.closest_traversed_point(origin, fruit.next, from)
        .filter(|site| {
            site.position.distance(origin) <= SWING_RANGE
                && site.position.distance(from) >= MIN_PULL
        })
}

fn draw_swing(giraffes: Query<(&Giraffe, &Transform)>, mut gizmos: Gizmos) {
    for (giraffe, tf) in &giraffes {
        if let Action::Swing {
            direction, elapsed, ..
        } = giraffe.action
            && (SWING_IMPACT..SWING_IMPACT + 0.15).contains(&elapsed)
        {
            let time = (elapsed - SWING_IMPACT) / 0.15;
            let pose = Isometry2d::new(
                tf.translation.truncate(),
                Rot2::radians(direction.to_angle() - std::f32::consts::FRAC_PI_2),
            );
            gizmos.arc_2d(
                pose,
                SWING_ANGLE * 2.0,
                SWING_RANGE - 9.0 * (1.0 - time),
                Color::srgba(1.0, 0.81, 0.36, (1.0 - time) * 0.9),
            );
        }
    }
}

fn in_swing(offset: Vec2, direction: Vec2) -> bool {
    let distance = offset.length();
    distance <= SWING_RANGE && offset.dot(direction) >= distance * SWING_ANGLE.cos()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::config::{AnimalKind, FruitKind};
    use crate::economy::LifeLost;

    fn test_app() -> App {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlaySfx>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .add_systems(PreStartup, model::prepare_assets);
        app
    }

    #[test]
    fn an_interrupted_snack_is_not_food_until_the_giraffe_finishes() {
        let mut app = test_app();
        app.insert_resource(Path(vec![Vec2::ZERO, Vec2::X * 250.0]))
            .add_systems(Update, fight);
        let giraffe = app
            .world_mut()
            .spawn((
                Giraffe {
                    swing_cooldown: 2.4,
                    ..default()
                },
                AnimalKind::Giraffe.info().base,
                Transform::default(),
            ))
            .id();
        let grape = app
            .world_mut()
            .spawn((
                Fruit {
                    kind: FruitKind::Grape,
                    hp: 3.0,
                    next: 1,
                    progress: 50.0,
                    slow: None,
                    poison: None,
                    pull: None,
                    meal: None,
                    constricted_by: None,
                    nest: None,
                    giraffe_pulls: Vec::new(),
                },
                Mesh2d::default(),
                Transform::from_xyz(50.0, 0.0, 1.0),
            ))
            .id();
        let step = |app: &mut App, ms| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(ms));
            app.update();
        };
        step(&mut app, 0);
        step(&mut app, 300);
        let fruit = app.world().get::<Fruit>(grape).unwrap();
        assert_eq!(fruit.meal.as_ref().unwrap().owner, giraffe);
        assert_eq!(fruit.eaten_by(), None);
        assert!(app.world().get::<Mesh3d>(grape).is_some());
        step(&mut app, 500);
        assert!(app.world().get::<Transform>(grape).unwrap().scale.x < 1.0);
        assert_eq!(app.world().get::<Fruit>(grape).unwrap().eaten_by(), None);
        step(&mut app, 850);
        assert_eq!(
            app.world().get::<Fruit>(grape).unwrap().eaten_by(),
            Some(giraffe)
        );
    }

    #[test]
    fn swing_covers_the_front_and_peripheral_fruit() {
        let direction = Vec2::X;
        assert!(in_swing(direction * 54.0, direction));
        assert!(in_swing(Vec2::from_angle(1.0) * SWING_RANGE, direction));
        assert!(!in_swing(Vec2::Y * 54.0, direction));
        assert!(!in_swing(direction * (SWING_RANGE + 1.0), direction));
    }

    #[test]
    fn tongue_pulls_across_a_bend_to_the_closest_traversed_lane() {
        let mut app = test_app();
        app.add_message::<LifeLost>()
            .insert_resource(Path(vec![
                Vec2::new(-120.0, 40.0),
                Vec2::new(260.0, 40.0),
                Vec2::new(260.0, 145.0),
                Vec2::new(-120.0, 145.0),
                Vec2::new(-120.0, 20.0),
                Vec2::new(260.0, 20.0),
            ]))
            .add_systems(Update, (move_fruits, fight).chain());
        let stats = AnimalKind::Giraffe.info().base;
        let tower = app
            .world_mut()
            .spawn((Giraffe::default(), stats, Transform::default()))
            .id();
        let add_fruit = |app: &mut App, x, y, next, progress| {
            app.world_mut()
                .spawn((
                    Fruit {
                        kind: FruitKind::Apple,
                        hp: 18.0,
                        next,
                        progress,
                        slow: None,
                        poison: None,
                        pull: None,
                        meal: None,
                        constricted_by: None,
                        nest: None,
                        giraffe_pulls: Vec::new(),
                    },
                    Transform::from_xyz(x, y, 1.0),
                ))
                .id()
        };
        let target = add_fruit(&mut app, 185.0, 145.0, 3, 560.0);
        let step = |app: &mut App, ms| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(ms));
            app.update();
        };
        step(&mut app, 16);
        step(&mut app, 300);
        let fruit = app.world().get::<Fruit>(target).unwrap();
        assert_eq!(fruit.hp, 17.0);
        let pull = fruit.pull.as_ref().unwrap();
        assert_eq!(pull.tower, tower);
        assert_eq!(pull.landing.next, 1);
        assert!(pull.landing.position.distance(Vec2::new(0.0, 40.0)) < 0.01);

        step(&mut app, 200);
        let pos = app.world().get::<Transform>(target).unwrap().translation;
        assert!(pos.x > 0.0 && pos.x < 185.0);
        assert!(pos.y > 40.0 && pos.y < 145.0);
        let nearby = add_fruit(&mut app, 0.0, 40.0, 1, 120.0);
        step(&mut app, 600);
        let landed = app.world().get::<Transform>(target).unwrap().translation;
        let fruit = app.world().get::<Fruit>(target).unwrap();
        assert_eq!(landed.y, 40.0);
        assert!(landed.x > 0.0);
        assert!(fruit.pull.is_none());
        assert_eq!(fruit.next, 1);
        assert!((fruit.progress - (120.0 + landed.x)).abs() < 0.01);
        assert_eq!(fruit.giraffe_pulls, vec![tower]);
        let path = app.world().resource::<Path>();
        assert!(landing_site(path, tower, Vec2::ZERO, Vec2::new(185.0, 145.0), fruit).is_none());
        assert!(tongue_can_hit(fruit, 200.0, 245.0));
        step(&mut app, 250);
        assert_eq!(app.world().get::<Fruit>(target).unwrap().hp, 14.0);
        assert_eq!(app.world().get::<Fruit>(nearby).unwrap().hp, 15.0);
    }

    #[test]
    fn tongue_lets_go_if_a_fruit_enters_neck_range_before_contact() {
        let mut app = test_app();
        app.insert_resource(Path(vec![Vec2::ZERO, Vec2::X * 250.0]))
            .add_systems(Update, fight);
        let target = app
            .world_mut()
            .spawn((
                Fruit {
                    kind: FruitKind::Apple,
                    hp: 18.0,
                    next: 1,
                    progress: 98.0,
                    slow: None,
                    poison: None,
                    pull: None,
                    meal: None,
                    constricted_by: None,
                    nest: None,
                    giraffe_pulls: Vec::new(),
                },
                Transform::from_xyz(98.0, 0.0, 1.0),
            ))
            .id();
        let tower = app
            .world_mut()
            .spawn((
                Giraffe {
                    swing_cooldown: 2.4,
                    ..default()
                },
                AnimalKind::Giraffe.info().base,
                Transform::default(),
            ))
            .id();
        app.update();
        assert!(matches!(
            app.world().get::<Giraffe>(tower).unwrap().action,
            Action::Extend { .. }
        ));
        app.world_mut()
            .get_mut::<Transform>(target)
            .unwrap()
            .translation
            .x = 80.0;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(170));
        app.update();
        let fruit = app.world().get::<Fruit>(target).unwrap();
        assert_eq!(fruit.hp, 18.0);
        assert!(fruit.pull.is_none());
        assert!(matches!(
            app.world().get::<Giraffe>(tower).unwrap().action,
            Action::Idle
        ));
    }
}
