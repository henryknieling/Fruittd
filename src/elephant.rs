mod model;

use bevy::prelude::*;

use crate::{
    GameState,
    audio::{PlaySfx, Sfx},
    config::{AnimalKind, TowerStats},
    economy::Digestion,
    enemy::{Fruit, move_fruits},
    projectile::kill_fruits,
};

pub use model::{ElephantAssets, spawn_model};

pub const TUSK_DAMAGE: f32 = 4.0;
pub const TUSK_RANGE: f32 = 65.0;
pub const TRUNK_RANGE: f32 = 94.0;
const STOMP_STEP: f32 = 38.0;
const STOMP_HIT: f32 = 0.34;
const STOMP_END: f32 = 0.65;
const TUSK_HIT: f32 = 0.15;
const TUSK_END: f32 = 0.34;
const TUSK_COOLDOWN: f32 = 1.1;
const GRAB_TIME: f32 = 0.24;
const LIFT_TIME: f32 = 0.39;

#[derive(Clone, Copy, Default)]
enum Strike {
    #[default]
    Idle,
    Stomp {
        center: Vec2,
        elapsed: f32,
    },
    Tusk {
        target: Entity,
        aim: Vec2,
        elapsed: f32,
    },
}

#[derive(Clone, Copy, Default)]
enum Trunk {
    #[default]
    Idle,
    Reach {
        target: Entity,
        elapsed: f32,
    },
    Eat {
        target: Entity,
        elapsed: f32,
        duration: f32,
    },
}

#[derive(Component)]
pub struct Elephant {
    facing: Vec2,
    stomp_cooldown: f32,
    tusk_cooldown: f32,
    trunk_cooldown: f32,
    strike: Strike,
    trunk: Trunk,
}

impl Default for Elephant {
    fn default() -> Self {
        Self {
            facing: Vec2::new(0.94, -0.34).normalize(),
            stomp_cooldown: 0.0,
            tusk_cooldown: 0.0,
            trunk_cooldown: 0.0,
            strike: Strike::Idle,
            trunk: Trunk::Idle,
        }
    }
}

impl Elephant {
    pub(crate) fn ready_to_drop(&self) -> bool {
        matches!(self.strike, Strike::Idle) && matches!(self.trunk, Trunk::Idle)
    }
}

pub struct ElephantPlugin;

impl Plugin for ElephantPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, model::prepare_assets)
            .add_systems(
                Update,
                fight
                    .after(move_fruits)
                    .before(kill_fruits)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(Update, model::animate.after(fight));
    }
}

type Fruits<'w, 's> =
    Query<'w, 's, (Entity, &'static mut Fruit, &'static mut Transform), Without<Elephant>>;

fn fight(
    mut sfx: MessageWriter<PlaySfx>,
    time: Res<Time>,
    mut elephants: Query<(
        Entity,
        &Transform,
        &TowerStats,
        &mut Elephant,
        Option<&Digestion>,
    )>,
    mut fruits: Fruits,
) {
    let dt = time.delta_secs();
    for (entity, tf, stats, mut elephant, digestion) in &mut elephants {
        let origin = tf.translation.truncate();
        elephant.stomp_cooldown = (elephant.stomp_cooldown - dt).max(0.0);
        elephant.tusk_cooldown = (elephant.tusk_cooldown - dt).max(0.0);
        elephant.trunk_cooldown = (elephant.trunk_cooldown - dt).max(0.0);
        let busy = digestion.is_some_and(Digestion::busy);
        if !busy || !matches!(elephant.strike, Strike::Idle) {
            advance_strike(&mut elephant, stats, origin, dt, &mut fruits, &mut sfx);
        }
        if !busy || !matches!(elephant.trunk, Trunk::Idle) {
            advance_trunk(&mut elephant, entity, origin, dt, &mut fruits);
        }
    }
}

fn advance_strike(
    elephant: &mut Elephant,
    stats: &TowerStats,
    origin: Vec2,
    dt: f32,
    fruits: &mut Fruits,
    sfx: &mut MessageWriter<PlaySfx>,
) {
    elephant.strike = match elephant.strike {
        Strike::Idle => {
            let tusk = (elephant.tusk_cooldown <= 0.0)
                .then(|| lead_fruit(fruits, origin, TUSK_RANGE, false))
                .flatten();
            let stomp = (elephant.stomp_cooldown <= 0.0)
                .then(|| {
                    let (_, target) = lead_fruit(fruits, origin, stats.range, false)?;
                    let center = target.clamp_length_max(STOMP_STEP);
                    let crowded = fruits
                        .iter()
                        .filter(|(_, fruit, tf)| {
                            fruit.can_be_targeted()
                                && fruit.meal.is_none()
                                && tf.translation.truncate().distance_squared(origin + center)
                                    <= stats.splash.powi(2)
                        })
                        .take(2)
                        .count()
                        == 2;
                    (crowded || tusk.is_none()).then_some(center)
                })
                .flatten();
            if let Some(center) = stomp {
                elephant.stomp_cooldown = stats.cooldown;
                elephant.facing = center.try_normalize().unwrap_or(elephant.facing);
                Strike::Stomp {
                    center,
                    elapsed: 0.0,
                }
            } else if let Some((target, aim)) = tusk {
                elephant.tusk_cooldown = TUSK_COOLDOWN;
                elephant.facing = aim.try_normalize().unwrap_or(elephant.facing);
                Strike::Tusk {
                    target,
                    aim,
                    elapsed: 0.0,
                }
            } else {
                Strike::Idle
            }
        }
        Strike::Stomp { center, elapsed } => {
            let next = elapsed + dt;
            if elapsed < STOMP_HIT && next >= STOMP_HIT {
                sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Elephant)));
                for (_, mut fruit, tf) in fruits.iter_mut() {
                    if fruit.can_be_targeted()
                        && fruit.meal.is_none()
                        && tf.translation.truncate().distance_squared(origin + center)
                            <= stats.splash.powi(2)
                    {
                        fruit.hp -= stats.damage;
                    }
                }
            }
            if next < STOMP_END {
                Strike::Stomp {
                    center,
                    elapsed: next,
                }
            } else {
                Strike::Idle
            }
        }
        Strike::Tusk {
            mut target,
            mut aim,
            elapsed,
        } => {
            let next = elapsed + dt;
            if elapsed < TUSK_HIT {
                let current = fruits
                    .get(target)
                    .ok()
                    .filter(|(_, fruit, tf)| {
                        fruit.can_be_targeted()
                            && fruit.meal.is_none()
                            && tf.translation.truncate().distance_squared(origin)
                                <= TUSK_RANGE.powi(2)
                    })
                    .map(|(_, _, tf)| (target, tf.translation.truncate() - origin))
                    .or_else(|| lead_fruit(fruits, origin, TUSK_RANGE, false));
                if let Some((entity, offset)) = current {
                    target = entity;
                    aim = offset;
                    elephant.facing = offset.try_normalize().unwrap_or(elephant.facing);
                    if next >= TUSK_HIT
                        && let Ok((_, mut fruit, _)) = fruits.get_mut(target)
                    {
                        sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Elephant)));
                        fruit.hp -= TUSK_DAMAGE;
                    }
                }
            }
            if next < TUSK_END {
                Strike::Tusk {
                    target,
                    aim,
                    elapsed: next,
                }
            } else {
                Strike::Idle
            }
        }
    };
}

fn advance_trunk(
    elephant: &mut Elephant,
    entity: Entity,
    origin: Vec2,
    dt: f32,
    fruits: &mut Fruits,
) {
    elephant.trunk = match elephant.trunk {
        Trunk::Idle if elephant.trunk_cooldown <= 0.0 => {
            if let Some((target, aim)) = lead_fruit(fruits, origin, TRUNK_RANGE, true) {
                if matches!(elephant.strike, Strike::Idle) {
                    elephant.facing = aim.try_normalize().unwrap_or(elephant.facing);
                }
                Trunk::Reach {
                    target,
                    elapsed: 0.0,
                }
            } else {
                Trunk::Idle
            }
        }
        Trunk::Idle => Trunk::Idle,
        Trunk::Reach { target, elapsed } => {
            let Ok((_, mut fruit, tf)) = fruits.get_mut(target) else {
                elephant.trunk = Trunk::Idle;
                return;
            };
            let pos = tf.translation.truncate();
            if !fruit.can_be_held() || pos.distance(origin) > TRUNK_RANGE {
                elephant.trunk_cooldown = 0.12;
                Trunk::Idle
            } else if elapsed + dt >= GRAB_TIME {
                let radius = fruit.kind.stats().radius;
                fruit.begin_meal(entity, &tf);
                Trunk::Eat {
                    target,
                    elapsed: 0.0,
                    duration: chewing_time(radius),
                }
            } else {
                Trunk::Reach {
                    target,
                    elapsed: elapsed + dt,
                }
            }
        }
        Trunk::Eat {
            target,
            elapsed,
            duration,
        } => {
            let Ok((_, mut fruit, mut tf)) = fruits.get_mut(target) else {
                elephant.trunk_cooldown = 0.28;
                elephant.trunk = Trunk::Idle;
                return;
            };
            if fruit.hp <= 0.0 || fruit.meal.as_ref().is_none_or(|meal| meal.owner != entity) {
                elephant.trunk_cooldown = 0.28;
                Trunk::Idle
            } else {
                let next = elapsed + dt;
                let before = ((elapsed - LIFT_TIME) / duration).clamp(0.0, 1.0);
                let chew = ((next - LIFT_TIME) / duration).clamp(0.0, 1.0);
                let size = 1.0 - 0.94 * chew;
                let radius = fruit.kind.stats().radius;
                let facing = elephant.facing;
                let side = Vec2::new(-facing.y, facing.x);
                let mouth = origin
                    + facing * (35.0 + 0.25 * radius * size)
                    + side * (13.0 + 0.38 * radius * size)
                    + Vec2::Y * 7.0;
                let meal = fruit.meal.as_ref().unwrap();
                let lift = (next / LIFT_TIME).clamp(0.0, 1.0);
                let smooth = lift * lift * (3.0 - 2.0 * lift);
                let center =
                    meal.anchor.lerp(mouth, smooth) + Vec2::Y * (lift * (1.0 - lift) * 22.0);
                tf.translation = tf
                    .translation
                    .truncate()
                    .move_towards(center, 290.0 * dt)
                    .extend(3.0);
                if fruit.chew(&mut tf, before, chew) {
                    elephant.trunk_cooldown = 0.28;
                    Trunk::Idle
                } else {
                    Trunk::Eat {
                        target,
                        elapsed: next,
                        duration,
                    }
                }
            }
        }
    };
}

fn lead_fruit(
    fruits: &Fruits,
    origin: Vec2,
    range: f32,
    for_trunk: bool,
) -> Option<(Entity, Vec2)> {
    fruits
        .iter()
        .filter(|(_, fruit, tf)| {
            fruit.can_be_targeted()
                && fruit.meal.is_none()
                && (!for_trunk || fruit.can_be_held())
                && tf.translation.truncate().distance_squared(origin) <= range.powi(2)
        })
        .max_by(|a, b| a.1.progress.total_cmp(&b.1.progress))
        .map(|(entity, _, tf)| (entity, tf.translation.truncate() - origin))
}

fn chewing_time(radius: f32) -> f32 {
    1.20 + (radius - 9.0).max(0.0) * 0.26
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{
        config::{AnimalKind, FruitKind},
        economy::{Bank, LifeLost},
        map::Path,
    };

    fn test_fruit(app: &mut App, kind: FruitKind, position: Vec2, progress: f32) -> Entity {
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
                Transform::from_translation(position.extend(1.0)),
            ))
            .id()
    }

    fn step(app: &mut App, ms: u64) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(ms));
        app.update();
    }

    #[test]
    fn stomp_damages_the_marked_group_while_the_trunk_eats_a_watermelon() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlaySfx>()
            .init_resource::<Bank>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<crate::fruit_art::FruitArt>()
            .add_message::<crate::economy::MealFinished>()
            .add_systems(Update, (fight, kill_fruits).chain());
        let elephant = app
            .world_mut()
            .spawn((
                Elephant::default(),
                AnimalKind::Elephant.info().base,
                Transform::default(),
            ))
            .id();
        let melon = test_fruit(&mut app, FruitKind::Watermelon, Vec2::new(84.0, 0.0), 300.0);
        let apple = test_fruit(&mut app, FruitKind::Apple, Vec2::new(65.0, 32.0), 200.0);
        let banana = test_fruit(&mut app, FruitKind::Banana, Vec2::new(89.0, -26.0), 100.0);
        let outside = test_fruit(&mut app, FruitKind::Apple, Vec2::new(70.0, 85.0), 25.0);

        step(&mut app, 0);
        step(&mut app, 250);
        let fruit = app.world().get::<Fruit>(melon).unwrap();
        assert_eq!(fruit.meal.as_ref().unwrap().owner, elephant);
        assert_eq!(fruit.hp, 120.0);
        step(&mut app, 100);
        assert_eq!(app.world().get::<Fruit>(apple).unwrap().hp, 15.0);
        assert_eq!(app.world().get::<Fruit>(banana).unwrap().hp, 7.0);
        assert_eq!(app.world().get::<Fruit>(outside).unwrap().hp, 18.0);
        step(&mut app, 1700);
        let fruit = app.world().get::<Fruit>(melon).unwrap();
        let tf = app.world().get::<Transform>(melon).unwrap();
        assert!(fruit.hp > 0.0 && fruit.hp < 120.0);
        assert!(tf.scale.x < 0.9 && tf.scale.x > 0.55);
        assert!(
            chewing_time(FruitKind::Grape.stats().radius) < chewing_time(fruit.kind.stats().radius)
        );

        step(&mut app, 4800);
        assert!(app.world().get::<Fruit>(melon).is_none());
        let world = app.world_mut();
        let remaining = world.query::<&Fruit>().iter(world).count();
        assert_eq!(remaining, 3, "a fully eaten fruit never splits");
        assert_eq!(world.resource::<Bank>().money, Bank::default().money);
        let meals = world.resource::<Messages<crate::economy::MealFinished>>();
        let mut cursor = meals.get_cursor();
        assert!(
            cursor
                .read(meals)
                .any(|meal| meal.owner == elephant && meal.kind == FruitKind::Watermelon)
        );
    }

    #[test]
    fn tusks_hit_one_close_fruit_and_a_grabbed_fruit_returns_to_its_path_on_sale() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlaySfx>()
            .add_message::<LifeLost>()
            .insert_resource(Path(vec![Vec2::new(-200.0, 0.0), Vec2::new(250.0, 0.0)]))
            .add_systems(Update, (move_fruits, fight).chain());
        let elephant = app
            .world_mut()
            .spawn((
                Elephant::default(),
                AnimalKind::Elephant.info().base,
                Transform::default(),
            ))
            .id();
        let apple = test_fruit(&mut app, FruitKind::Apple, Vec2::new(48.0, 0.0), 230.0);
        step(&mut app, 0);
        step(&mut app, 160);
        assert_eq!(app.world().get::<Fruit>(apple).unwrap().hp, 14.0);
        step(&mut app, 100);
        let anchor = app
            .world()
            .get::<Fruit>(apple)
            .unwrap()
            .meal
            .as_ref()
            .unwrap()
            .anchor;
        step(&mut app, 850);
        assert!(app.world().get::<Transform>(apple).unwrap().scale.x < 1.0);
        app.world_mut().despawn(elephant);
        step(&mut app, 0);
        assert!(app.world().get::<Fruit>(apple).unwrap().meal.is_none());
        let tf = app.world().get::<Transform>(apple).unwrap();
        assert_eq!(tf.translation.truncate(), anchor);
        assert_eq!(tf.scale, Vec3::ONE);
        step(&mut app, 16);
        assert!(app.world().get::<Transform>(apple).unwrap().translation.x > anchor.x);
    }
}
