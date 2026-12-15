mod model;

use bevy::{camera::visibility::RenderLayers, prelude::*};

use crate::{
    GameEntity, GameState,
    audio::{PlaySfx, Sfx},
    config::{AnimalKind, FruitKind, TowerStats},
    economy::Digestion,
    enemy::{Fruit, move_fruits},
    projectile::{Projectile, move_projectiles},
    tower_models::MODEL_LAYER,
};

pub use model::{MonkeyAssets, spawn_model};

const RELEASE: f32 = 0.30;
const FOLLOW_THROUGH: f32 = 0.55;
const DEFAULT_FACING: Vec2 = Vec2::new(0.94, -0.342);
const NUT_HEIGHT: f32 = 76.0;
pub const TAIL_RANGE: f32 = 68.0;
const TAIL_REACH: f32 = 0.26;
const TAIL_LIFT: f32 = 0.43;
const TAIL_CHEW: f32 = 3.0;
const HELD_FRUIT_Z: f32 = 55.0;

#[derive(Component)]
pub struct Monkey {
    cooldown: f32,
    facing: Vec2,
    motion: Option<Throw>,
    tail: Tail,
    tail_recovery: f32,
}

impl Default for Monkey {
    fn default() -> Self {
        Self {
            cooldown: 0.0,
            facing: DEFAULT_FACING,
            motion: None,
            tail: Tail::Idle,
            tail_recovery: 0.0,
        }
    }
}

impl Monkey {
    pub(crate) fn ready_to_drop(&self) -> bool {
        self.motion.is_none() && matches!(self.tail, Tail::Idle)
    }
}

#[derive(Clone, Copy)]
struct Throw {
    target: Entity,
    last_target: Vec2,
    elapsed: f32,
}

#[derive(Clone, Copy)]
enum Tail {
    Idle,
    Reach { target: Entity, elapsed: f32 },
    Eat { target: Entity, elapsed: f32 },
}

#[derive(Component)]
struct ThrownNut;

pub struct MonkeyPlugin;

impl Plugin for MonkeyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, model::prepare_assets)
            .add_systems(
                Update,
                feed_with_tail
                    .after(move_fruits)
                    .before(throw_nuts)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                throw_nuts
                    .after(move_fruits)
                    .before(move_projectiles)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(Update, model::animate.after(throw_nuts))
            .add_systems(
                Update,
                draw_throw_arc
                    .after(throw_nuts)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                tumble_nuts
                    .after(move_projectiles)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn throw_nuts(
    mut commands: Commands,
    mut sfx: MessageWriter<PlaySfx>,
    time: Res<Time>,
    assets: Res<MonkeyAssets>,
    mut monkeys: Query<(&Transform, &TowerStats, &mut Monkey, Option<&Digestion>)>,
    fruits: Query<(Entity, &Fruit, &Transform)>,
) {
    let dt = time.delta_secs();
    for (tf, stats, mut monkey, digestion) in &mut monkeys {
        let origin = tf.translation.truncate();
        let tail_target = match monkey.tail {
            Tail::Reach { target, .. } | Tail::Eat { target, .. } => Some(target),
            Tail::Idle => None,
        };
        let in_reach = |entity: Entity, fruit: &Fruit, tf: &Transform| {
            Some(entity) != tail_target
                && fruit.can_be_targeted()
                && fruit.meal.is_none()
                && tf.translation.truncate().distance_squared(origin) <= stats.range.powi(2)
        };
        let choose_target = || {
            fruits
                .iter()
                .filter(|(entity, fruit, tf)| in_reach(*entity, fruit, tf))
                .max_by(|a, b| a.1.progress.total_cmp(&b.1.progress))
        };
        monkey.cooldown = (monkey.cooldown - dt).max(0.0);
        let Some(mut motion) = monkey.motion else {
            if monkey.cooldown <= 0.0
                && !digestion.is_some_and(Digestion::busy)
                && let Some((target, _, target_tf)) = choose_target()
            {
                let aim = target_tf.translation.truncate() - origin;
                monkey.facing = aim.try_normalize().unwrap_or(monkey.facing);
                monkey.cooldown = stats.cooldown;
                monkey.motion = Some(Throw {
                    target,
                    last_target: target_tf.translation.truncate(),
                    elapsed: 0.0,
                });
            }
            continue;
        };
        let next = motion.elapsed + dt;
        if motion.elapsed < RELEASE {
            let target = fruits
                .get(motion.target)
                .ok()
                .filter(|(entity, fruit, tf)| in_reach(*entity, fruit, tf))
                .or_else(choose_target);
            if let Some((target, _, target_tf)) = target {
                motion.target = target;
                motion.last_target = target_tf.translation.truncate();
                let aim = motion.last_target - origin;
                monkey.facing = aim.try_normalize().unwrap_or(monkey.facing);
            }
            if next >= RELEASE {
                sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Monkey)));
                let release = tf.translation + held_nut_position(monkey.facing, RELEASE);
                let mut projectile = Projectile::new(motion.target, stats);
                projectile.fallback_target = Some(motion.last_target);
                let nut = commands
                    .spawn((
                        GameEntity,
                        ThrownNut,
                        projectile,
                        Transform::from_translation(release),
                        Visibility::Inherited,
                    ))
                    .id();
                model::spawn_nut(&mut commands, &assets, nut);
            }
        }
        motion.elapsed = next;
        monkey.motion = (next < FOLLOW_THROUGH).then_some(motion);
    }
}

// All keyframes stay on the positive X side of the monkey's local arm joint.
fn throwing_hand(facing: Vec2, elapsed: f32) -> Vec3 {
    const POSES: [(f32, Vec3); 6] = [
        (0.0, Vec3::new(13.0, -2.0, 8.0)),
        (0.12, Vec3::new(16.0, 7.0, -2.0)),
        (0.21, Vec3::new(17.0, 16.0, -10.0)),
        (RELEASE, Vec3::new(13.0, 12.0, 22.0)),
        (0.39, Vec3::new(12.0, 1.0, 20.0)),
        (FOLLOW_THROUGH, Vec3::new(13.0, -2.0, 8.0)),
    ];
    let (a, b) = POSES
        .windows(2)
        .find(|pair| elapsed <= pair[1].0)
        .map_or((POSES[4], POSES[5]), |pair| (pair[0], pair[1]));
    let t = ((elapsed - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    model::facing_rotation(facing) * a.1.lerp(b.1, t * t * (3.0 - 2.0 * t))
}

fn held_nut_position(facing: Vec2, elapsed: f32) -> Vec3 {
    (throwing_hand(facing, elapsed).truncate() + Vec2::Y * 3.4).extend(NUT_HEIGHT)
}

fn feed_with_tail(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<MonkeyAssets>,
    mut monkeys: Query<(Entity, &Transform, &mut Monkey, Option<&Digestion>)>,
    mut fruits: Query<(Entity, &mut Fruit, &mut Transform, Option<&Mesh2d>), Without<Monkey>>,
) {
    let dt = time.delta_secs();
    for (owner, transform, mut monkey, digestion) in &mut monkeys {
        let origin = transform.translation.truncate();
        monkey.tail_recovery = (monkey.tail_recovery - dt).max(0.0);
        if let Tail::Eat { target, elapsed } = monkey.tail {
            if let Ok((_, mut fruit, mut tf, _)) = fruits.get_mut(target)
                && fruit.hp > 0.0
                && let Some(meal) = &fruit.meal
                && meal.owner == owner
            {
                let next = elapsed + dt;
                let before = ((elapsed - TAIL_LIFT) / TAIL_CHEW).clamp(0.0, 1.0);
                let after = ((next - TAIL_LIFT) / TAIL_CHEW).clamp(0.0, 1.0);
                let lift = (next / TAIL_LIFT).clamp(0.0, 1.0);
                let ease = lift * lift * (3.0 - 2.0 * lift);
                let radius = fruit.kind.stats().radius * (1.0 - 0.94 * after);
                let mouth = origin
                    + (model::facing_rotation(monkey.facing)
                        * Vec3::new(-13.0 - radius * 0.36, 12.0, 14.0))
                    .truncate();
                let position =
                    meal.anchor.lerp(mouth, ease) + Vec2::Y * (lift * (1.0 - lift) * 20.0);
                tf.translation = tf
                    .translation
                    .truncate()
                    .move_towards(position, 270.0 * dt)
                    .extend(HELD_FRUIT_Z);
                if !fruit.chew(&mut tf, before, after) {
                    monkey.tail = Tail::Eat {
                        target,
                        elapsed: next,
                    };
                    continue;
                }
            }
            monkey.tail = Tail::Idle;
            monkey.tail_recovery = 0.28;
            continue;
        }
        if monkey.tail_recovery > 0.0 || digestion.is_some_and(Digestion::busy) {
            monkey.tail = Tail::Idle;
            continue;
        }
        let grape = fruits
            .iter()
            .filter(|(_, fruit, tf, _)| {
                fruit.kind == FruitKind::Grape
                    && fruit.can_be_held()
                    && tf.translation.truncate().distance_squared(origin) <= TAIL_RANGE.powi(2)
            })
            .max_by(|a, b| a.1.progress.total_cmp(&b.1.progress))
            .map(|(target, _, _, _)| target);
        monkey.tail = match (monkey.tail, grape) {
            (Tail::Reach { target, elapsed }, Some(grape)) if target == grape => {
                if elapsed + dt >= TAIL_REACH
                    && let Ok((_, mut fruit, mut tf, mesh)) = fruits.get_mut(target)
                {
                    fruit.begin_meal(owner, &tf);
                    tf.translation.z = HELD_FRUIT_Z;
                    if let Some(mesh) = mesh {
                        // Render the same fruit through the animal camera while it is held.
                        commands.entity(target).insert((
                            Mesh3d(mesh.0.clone()),
                            MeshMaterial3d(assets.grape_material.clone()),
                            RenderLayers::layer(MODEL_LAYER),
                        ));
                    }
                    Tail::Eat {
                        target,
                        elapsed: 0.0,
                    }
                } else {
                    Tail::Reach {
                        target,
                        elapsed: elapsed + dt,
                    }
                }
            }
            (_, Some(target)) => Tail::Reach {
                target,
                elapsed: 0.0,
            },
            (_, None) => Tail::Idle,
        };
    }
}

fn draw_throw_arc(monkeys: Query<(&Monkey, &Transform)>, mut gizmos: Gizmos) {
    for (monkey, tf) in &monkeys {
        let Some(throw) = monkey.motion else { continue };
        let elapsed = throw.elapsed;
        if (RELEASE - 0.05..RELEASE + 0.09).contains(&elapsed) {
            let opacity = (1.0 - (elapsed - RELEASE).max(0.0) / 0.09) * 0.78;
            let first = (elapsed - 0.075).max(0.21);
            let points = (0..=8).map(|i| {
                let sample = first.lerp(elapsed, i as f32 / 8.0);
                tf.translation.truncate() + throwing_hand(monkey.facing, sample).truncate()
            });
            gizmos.linestrip_2d(points, Color::srgba(1.0, 0.87, 0.52, opacity));
        }
    }
}

fn tumble_nuts(time: Res<Time>, mut nuts: Query<&mut Transform, With<ThrownNut>>) {
    for mut nut in &mut nuts {
        nut.rotate_local_z(time.delta_secs() * 18.0);
        nut.rotate_local_y(time.delta_secs() * 10.0);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{config::AnimalKind, economy::LifeLost, map::Path};

    #[test]
    fn winds_up_then_releases_exactly_one_nut_from_the_hand() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlaySfx>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(PreStartup, model::prepare_assets)
            .add_systems(Update, throw_nuts);
        let origin = Vec3::new(0.0, 0.0, 2.0);
        let monkey = app
            .world_mut()
            .spawn((
                Monkey::default(),
                AnimalKind::Monkey.info().base,
                Transform::from_translation(origin),
            ))
            .id();
        let target = app
            .world_mut()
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
                Transform::from_xyz(100.0, 0.0, 1.0),
            ))
            .id();
        let tick = |app: &mut App, ms| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(ms));
            app.update();
        };
        let projectile_count = |app: &mut App| {
            let world = app.world_mut();
            world.query::<&Projectile>().iter(world).count()
        };

        tick(&mut app, 0);
        tick(&mut app, 210);
        assert_eq!(projectile_count(&mut app), 0);
        for direction in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            let local = model::facing_rotation(direction).inverse();
            for frame in 0..=55 {
                let hand = local * throwing_hand(direction, frame as f32 / 100.0);
                assert!(hand.x > 11.9, "throwing hand stays on its own side");
            }
        }
        tick(&mut app, 95);

        let world = app.world_mut();
        let (projectile, tf) = world
            .query::<(&Projectile, &Transform)>()
            .single(world)
            .unwrap();
        assert_eq!(projectile.target, target);
        assert_eq!(projectile.damage, 1.0);
        assert_eq!(tf.translation, origin + held_nut_position(Vec2::X, RELEASE));
        assert!(tf.translation.x > 20.0);
        tick(&mut app, 130);
        assert_eq!(projectile_count(&mut app), 1);
        assert!(app.world().get::<Monkey>(monkey).unwrap().motion.is_some());

        app.add_systems(Update, move_projectiles.after(throw_nuts));
        tick(&mut app, 200);
        assert_eq!(projectile_count(&mut app), 0);
        assert_eq!(app.world().get::<Fruit>(target).unwrap().hp, 17.0);
    }

    #[test]
    fn tail_only_grabs_grapes_and_restores_their_render_layer_on_sale() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlaySfx>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(PreStartup, model::prepare_assets)
            .add_systems(Update, feed_with_tail);
        let monkey = app
            .world_mut()
            .spawn((Monkey::default(), Transform::default()))
            .id();
        let add_fruit = |app: &mut App, kind: FruitKind, x, progress| {
            app.world_mut()
                .spawn((
                    Fruit {
                        kind,
                        hp: kind.stats().hp,
                        next: 1,
                        progress,
                        slow: None,
                        poison: None,
                        pull: None,
                        meal: None,
                        constricted_by: None,
                        nest: None,
                        giraffe_pulls: Vec::new(),
                    },
                    Transform::from_xyz(x, 0.0, 1.0),
                    Mesh2d::default(),
                ))
                .id()
        };
        let large = [
            add_fruit(&mut app, FruitKind::Strawberry, 51.0, 100.0),
            add_fruit(&mut app, FruitKind::Banana, 52.0, 200.0),
            add_fruit(&mut app, FruitKind::Apple, 49.0, 400.0),
            add_fruit(&mut app, FruitKind::Pineapple, 48.0, 300.0),
            add_fruit(&mut app, FruitKind::Watermelon, 50.0, 500.0),
        ];
        let grape = add_fruit(&mut app, FruitKind::Grape, 56.0, 10.0);
        let other_grape = add_fruit(&mut app, FruitKind::Grape, 53.0, 1.0);
        let tick = |app: &mut App, millis| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(millis));
            app.update();
        };
        tick(&mut app, 0);
        tick(&mut app, 260);
        let held = app.world().get::<Fruit>(grape).unwrap();
        assert_eq!(held.meal.as_ref().unwrap().owner, monkey);
        assert_eq!(
            app.world().get::<RenderLayers>(grape),
            Some(&RenderLayers::layer(MODEL_LAYER))
        );
        assert_eq!(
            app.world().get::<Transform>(grape).unwrap().translation.z,
            HELD_FRUIT_Z
        );
        assert_eq!(held.hp, 3.0);
        assert!(
            large
                .iter()
                .all(|&entity| app.world().get::<Fruit>(entity).unwrap().meal.is_none())
        );
        assert!(
            app.world()
                .get::<Fruit>(other_grape)
                .unwrap()
                .meal
                .is_none()
        );
        tick(&mut app, 1000);
        let held = app.world().get::<Fruit>(grape).unwrap();
        assert!(held.hp > 0.0 && held.hp < 3.0);
        let size = app.world().get::<Transform>(grape).unwrap().scale.x;
        assert!(size > 0.8 && size < 0.85);
        tick(&mut app, 1100);
        let later_size = app.world().get::<Transform>(grape).unwrap().scale.x;
        assert!(later_size > 0.0 && later_size < size);
        assert!(app.world().get::<Fruit>(grape).unwrap().hp > 0.0);
        tick(&mut app, 1400);
        assert!(
            app.world()
                .get::<Fruit>(grape)
                .unwrap()
                .meal
                .as_ref()
                .unwrap()
                .eaten
        );
        app.world_mut().despawn(grape);
        app.world_mut().despawn(other_grape);
        tick(&mut app, 500);
        tick(&mut app, 500);
        assert!(matches!(
            app.world().get::<Monkey>(monkey).unwrap().tail,
            Tail::Idle
        ));
        assert!(
            large
                .iter()
                .all(|&entity| app.world().get::<Fruit>(entity).unwrap().meal.is_none())
        );
        let grape = add_fruit(&mut app, FruitKind::Grape, 50.0, 20.0);
        tick(&mut app, 0);
        tick(&mut app, 260);
        assert!(app.world().get::<Mesh3d>(grape).is_some());

        app.world_mut().despawn(monkey);
        app.add_message::<LifeLost>()
            .insert_resource(Path(vec![Vec2::ZERO, Vec2::X * 100.0]))
            .add_systems(Update, move_fruits);
        tick(&mut app, 0);
        assert!(app.world().get::<Mesh3d>(grape).is_none());
        assert!(app.world().get::<RenderLayers>(grape).is_none());
        assert!(app.world().get::<Mesh2d>(grape).is_some());
        assert_eq!(
            app.world().get::<Transform>(grape).unwrap().translation.z,
            1.0
        );
    }

    #[test]
    fn a_nut_keeps_flying_to_the_last_position_when_its_target_disappears() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlaySfx>()
            .add_systems(Update, move_projectiles);
        let target = app.world_mut().spawn_empty().id();
        app.world_mut().despawn(target);
        let mut nut = Projectile::new(target, &AnimalKind::Monkey.info().base);
        nut.fallback_target = Some(Vec2::new(100.0, 0.0));
        let nut = app
            .world_mut()
            .spawn((nut, Transform::from_xyz(0.0, 0.0, NUT_HEIGHT)))
            .id();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(100));
        app.update();
        let translation = app.world().get::<Transform>(nut).unwrap().translation;
        assert!(translation.x > 40.0 && translation.x < 100.0);
        assert_eq!(translation.z, NUT_HEIGHT);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(200));
        app.update();
        assert!(app.world().get::<Projectile>(nut).is_none());
    }
}
