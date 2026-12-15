mod model;

use bevy::{
    camera::visibility::RenderLayers,
    gizmos::config::{GizmoConfig, GizmoLineConfig},
    prelude::*,
};

use crate::{
    GameState,
    audio::{PlaySfx, Sfx},
    config::{AnimalKind, FruitKind, TowerStats},
    economy::Digestion,
    enemy::{Fruit, NestFruit, move_fruits, tick_poison},
    projectile::move_projectiles,
    tower_models::MODEL_LAYER,
};

pub use model::{ParrotAssets, spawn_model};

const PATROL_SPEED: f32 = 125.0;
const DIVE_SPEED: f32 = 300.0;
const CARRY_SPEED: f32 = 132.0;
const RETURN_SPEED: f32 = 185.0;
const CONTACT: f32 = 15.0;
const WINDUP: f32 = 0.19;
const SWING_TIME: f32 = 0.09;
const RECOVERY: f32 = 0.37;
pub const SWIPE_RADIUS: f32 = 24.0;
const NEST_FOOD: Vec2 = Vec2::new(0.0, 3.0);
const NEST_PERCH: Vec2 = Vec2::new(-16.5, -11.5);
const NEST_FOOD_HEIGHT: f32 = 17.0;
const LIFT_TIME: f32 = 0.19;
const LAND_TIME: f32 = 0.32;
const DROP_TIME: f32 = 0.25;
const PECK_TIME: f32 = 0.39;
const PECK_IMPACT: f32 = 0.66;
const DEFAULT_HEADING: Vec2 = Vec2::new(0.86, -0.51);
const START_POSITION: Vec2 = Vec2::new(-29.0, 21.0);

#[derive(Component)]
pub struct Parrot {
    position: Vec2,
    heading: Vec2,
    orbit: f32,
    altitude: f32,
    perch: f32,
    cooldown: f32,
    stored: Option<Entity>,
    chewing: f32,
    peck_elapsed: f32,
    action: Action,
}

impl Default for Parrot {
    fn default() -> Self {
        Self {
            position: START_POSITION,
            heading: DEFAULT_HEADING,
            orbit: 2.3,
            altitude: 39.0,
            perch: 0.0,
            cooldown: 0.0,
            stored: None,
            chewing: 0.0,
            peck_elapsed: 0.0,
            action: Action::Patrol,
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    Patrol,
    Fetch(Entity),
    Carry {
        pickup: Vec3,
        elapsed: f32,
    },
    Return,
    Land {
        elapsed: f32,
        carrying: bool,
    },
    Dive(Entity),
    Windup {
        target: Entity,
        elapsed: f32,
        side: f32,
    },
    Swipe {
        center: Vec2,
        elapsed: f32,
        side: f32,
    },
    Eat,
}

impl Parrot {
    pub(crate) fn ready_to_drop(&self) -> bool {
        self.perch >= 1.0
    }

    fn fly_to(&mut self, goal: Vec2, speed: f32, dt: f32) {
        if let Some(direction) = (goal - self.position).try_normalize() {
            self.turn_toward(direction, dt);
            self.position = self.position.move_towards(goal, speed * dt);
        }
    }

    fn turn_toward(&mut self, direction: Vec2, dt: f32) {
        let turn = self
            .heading
            .angle_to(direction)
            .clamp(-14.0 * dt, 14.0 * dt);
        self.heading = Vec2::from_angle(turn).rotate(self.heading);
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn nest_food_position() -> Vec3 {
    NEST_FOOD.extend(NEST_FOOD_HEIGHT)
}

fn nest_food_scale(chewing: f32) -> f32 {
    0.82 * (1.0 - 0.94 * chewing)
}

#[derive(Default, Reflect, GizmoConfigGroup)]
struct ParrotEffects;

pub struct ParrotPlugin;

impl Plugin for ParrotPlugin {
    fn build(&self, app: &mut App) {
        app.insert_gizmo_config(
            ParrotEffects,
            GizmoConfig {
                line: GizmoLineConfig {
                    width: 3.5,
                    ..default()
                },
                ..default()
            },
        )
        .add_systems(PreStartup, model::prepare_assets)
        .add_systems(
            Update,
            fly_and_fight
                .after(move_fruits)
                .before(tick_poison)
                .before(move_projectiles)
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(Update, model::animate.after(fly_and_fight))
        .add_systems(
            Update,
            draw_effects
                .after(fly_and_fight)
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn fly_and_fight(
    mut commands: Commands,
    mut sfx: MessageWriter<PlaySfx>,
    time: Res<Time>,
    assets: Res<ParrotAssets>,
    mut parrots: Query<(
        Entity,
        &Transform,
        &TowerStats,
        &mut Parrot,
        Option<&Digestion>,
    )>,
    mut fruits: Query<(Entity, &mut Fruit, &mut Transform, Option<&Mesh2d>), Without<Parrot>>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    for (owner, transform, stats, mut parrot, digestion) in &mut parrots {
        let origin = transform.translation.truncate();
        let in_range = |position: Vec2| position.distance_squared(origin) <= stats.range.powi(2);
        let active = |fruit: &Fruit, tf: &Transform| {
            fruit.can_be_targeted() && in_range(tf.translation.truncate())
        };
        let small = |fruit: &Fruit| {
            matches!(fruit.kind, FruitKind::Grape | FruitKind::Strawberry) && fruit.can_be_held()
        };
        parrot.cooldown = (parrot.cooldown - dt).max(0.0);
        if parrot.ready_to_drop() && digestion.is_some_and(Digestion::busy) {
            parrot.stored = None;
            parrot.peck_elapsed = 0.0;
            parrot.action = Action::Patrol;
            continue;
        }
        let height = match parrot.action {
            Action::Fetch(_) => 23.0,
            Action::Dive(_) | Action::Windup { .. } | Action::Swipe { .. } => 28.0,
            Action::Carry { elapsed, .. } => 25.0 + 18.0 * ease(elapsed / 0.34),
            Action::Return | Action::Land { .. } | Action::Eat => 35.0,
            Action::Patrol => 39.0,
        };
        parrot.altitude += (height - parrot.altitude).clamp(-104.0 * dt, 104.0 * dt);
        if !matches!(parrot.action, Action::Land { .. } | Action::Eat) {
            parrot.perch = (parrot.perch - dt / 0.23).max(0.0);
        }
        if parrot.stored.is_some_and(|entity| !fruits.contains(entity)) {
            parrot.stored = None;
            parrot.action = Action::Patrol;
        }
        let lead_fruit = fruits
            .iter()
            .filter(|(_, fruit, tf, _)| active(fruit, tf))
            .max_by(|a, b| a.1.progress.total_cmp(&b.1.progress))
            .map(|(entity, _, _, _)| entity);

        match parrot.action {
            Action::Patrol => {
                let pickup = if parrot.stored.is_none() {
                    fruits
                        .iter()
                        .filter(|(_, fruit, tf, _)| {
                            small(fruit) && in_range(tf.translation.truncate())
                        })
                        .min_by(|a, b| {
                            let bird = origin + parrot.position;
                            a.2.translation
                                .truncate()
                                .distance_squared(bird)
                                .total_cmp(&b.2.translation.truncate().distance_squared(bird))
                        })
                        .map(|(entity, _, _, _)| entity)
                } else {
                    None
                };
                parrot.action = match (pickup, lead_fruit, parrot.stored) {
                    (Some(target), _, _) => Action::Fetch(target),
                    (_, Some(target), _) if parrot.cooldown <= 0.0 => Action::Dive(target),
                    (_, None, Some(_)) => Action::Return,
                    _ => Action::Patrol,
                };
                if matches!(parrot.action, Action::Patrol) {
                    let oval = Vec2::new(47.0, 35.0);
                    let goal = Vec2::from_angle(parrot.orbit) * oval;
                    if parrot.position.distance_squared(goal) < 144.0 {
                        parrot.orbit = (parrot.orbit + dt * 2.55).rem_euclid(std::f32::consts::TAU);
                    }
                    parrot.fly_to(goal, PATROL_SPEED, dt);
                }
            }
            Action::Fetch(target) => {
                let Ok((_, mut fruit, tf, mesh)) = fruits.get_mut(target) else {
                    parrot.action = Action::Patrol;
                    continue;
                };
                let anchor = tf.translation.truncate();
                if !small(&fruit) || !in_range(anchor) {
                    parrot.action = Action::Patrol;
                    continue;
                }
                let goal = anchor - origin;
                parrot.fly_to(goal, DIVE_SPEED, dt);
                if parrot.position.distance_squared(goal) <= CONTACT.powi(2) {
                    fruit.nest = Some(NestFruit {
                        owner,
                        anchor,
                        scale: tf.scale,
                        start_hp: fruit.hp,
                    });
                    parrot.stored = Some(target);
                    parrot.chewing = 0.0;
                    parrot.peck_elapsed = 0.0;
                    let pickup = tf.translation;
                    parrot.action = Action::Carry {
                        pickup,
                        elapsed: 0.0,
                    };
                    if mesh.is_some() {
                        let (berry, material) = assets.food(fruit.kind);
                        commands.entity(target).insert((
                            Mesh3d(berry),
                            MeshMaterial3d(material),
                            RenderLayers::layer(MODEL_LAYER),
                        ));
                    }
                }
            }
            Action::Carry { pickup, elapsed } => {
                let next = elapsed + dt;
                let flight_time = next - elapsed.max(LIFT_TIME);
                if flight_time > 0.0 {
                    parrot.fly_to(NEST_PERCH, CARRY_SPEED, flight_time);
                }
                if parrot.position == NEST_PERCH {
                    parrot.action = Action::Land {
                        elapsed: 0.0,
                        carrying: true,
                    };
                } else {
                    parrot.action = Action::Carry {
                        pickup,
                        elapsed: next,
                    };
                }
            }
            Action::Return => {
                if lead_fruit.is_some() {
                    parrot.action = Action::Patrol;
                    continue;
                }
                parrot.fly_to(NEST_PERCH, RETURN_SPEED, dt);
                if parrot.position == NEST_PERCH {
                    parrot.action = Action::Land {
                        elapsed: 0.0,
                        carrying: false,
                    };
                }
            }
            Action::Land { elapsed, carrying } => {
                if !carrying && lead_fruit.is_some() {
                    parrot.action = Action::Patrol;
                    continue;
                }
                let elapsed = elapsed + dt;
                parrot.perch = (elapsed / LAND_TIME).min(1.0);
                let duration = if carrying {
                    LAND_TIME + DROP_TIME
                } else {
                    LAND_TIME
                };
                parrot.action = if elapsed < duration {
                    Action::Land { elapsed, carrying }
                } else if lead_fruit.is_none() {
                    Action::Eat
                } else {
                    Action::Patrol
                };
            }
            Action::Dive(target) | Action::Windup { target, .. } => {
                let Some((_, _, tf, _)) = fruits
                    .get(target)
                    .ok()
                    .filter(|(_, fruit, tf, _)| active(fruit, tf))
                else {
                    parrot.action = Action::Patrol;
                    continue;
                };
                let target_position = tf.translation.truncate();
                let goal = target_position - origin;
                let direction = (goal - parrot.position)
                    .try_normalize()
                    .unwrap_or(parrot.heading);
                parrot.fly_to(goal - direction * CONTACT, DIVE_SPEED, dt);
                if parrot.position.distance_squared(goal) > (CONTACT + 5.0).powi(2) {
                    parrot.action = Action::Dive(target);
                    continue;
                }
                let (elapsed, side) = match parrot.action {
                    Action::Windup { elapsed, side, .. } => (elapsed + dt, side),
                    _ => (
                        0.0,
                        if parrot.heading.perp_dot(direction) >= 0.0 {
                            1.0
                        } else {
                            -1.0
                        },
                    ),
                };
                if elapsed < WINDUP + SWING_TIME {
                    parrot.action = Action::Windup {
                        target,
                        elapsed,
                        side,
                    };
                    continue;
                }
                for (_, mut fruit, tf, _) in &mut fruits {
                    let position = tf.translation.truncate();
                    if active(&fruit, &tf)
                        && position.distance_squared(target_position) <= SWIPE_RADIUS.powi(2)
                    {
                        fruit.hp -= stats.damage;
                    }
                }
                sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Parrot)));
                parrot.cooldown = stats.cooldown;
                parrot.action = Action::Swipe {
                    center: target_position,
                    elapsed: 0.0,
                    side,
                };
            }
            Action::Swipe {
                center,
                elapsed,
                side,
            } => {
                parrot.position = (parrot.position
                    + parrot.heading * 75.0 * dt.min(RECOVERY - elapsed))
                .clamp_length_max(stats.range);
                let elapsed = elapsed + dt;
                parrot.action = if elapsed >= RECOVERY {
                    Action::Patrol
                } else {
                    Action::Swipe {
                        center,
                        elapsed,
                        side,
                    }
                };
            }
            Action::Eat => {
                let Some(target) = parrot.stored else {
                    parrot.action = Action::Patrol;
                    continue;
                };
                if let Some(target) = lead_fruit {
                    parrot.peck_elapsed = 0.0;
                    parrot.action = if parrot.cooldown <= 0.0 {
                        Action::Dive(target)
                    } else {
                        Action::Patrol
                    };
                    continue;
                }
                let Ok((_, mut fruit, _, _)) = fruits.get_mut(target) else {
                    continue;
                };
                let Some(food) = &fruit.nest else {
                    parrot.stored = None;
                    parrot.action = Action::Patrol;
                    continue;
                };
                let bites = if fruit.kind == FruitKind::Grape {
                    4.0
                } else {
                    6.0
                };
                let next = parrot.peck_elapsed + dt;
                let strike = PECK_TIME * PECK_IMPACT;
                let before = ((parrot.peck_elapsed + PECK_TIME - strike) / PECK_TIME).floor();
                let after = ((next + PECK_TIME - strike) / PECK_TIME).floor();
                if after > before {
                    parrot.chewing =
                        ((parrot.chewing * bites + after - before).round() / bites).min(1.0);
                    fruit.hp = food.start_hp * (1.0 - parrot.chewing);
                }
                parrot.peck_elapsed = next.rem_euclid(PECK_TIME);
            }
        }

        if let Some(target) = parrot.stored
            && let Ok((_, fruit, mut tf, _)) = fruits.get_mut(target)
            && let Some(food) = &fruit.nest
        {
            let radius = fruit.kind.stats().radius;
            let grip = model::food_in_beak(&parrot, now, transform.translation, radius);
            let bowl = transform.translation + nest_food_position();
            let (position, scale) = match parrot.action {
                Action::Carry { pickup, elapsed } => {
                    (pickup.lerp(grip, ease(elapsed / LIFT_TIME)), 1.0)
                }
                Action::Land {
                    elapsed,
                    carrying: true,
                } => {
                    let t = ((elapsed - LAND_TIME) / DROP_TIME).clamp(0.0, 1.0);
                    // Keep the berry locked to the beak until release, then let it drop into the bowl.
                    (
                        grip.lerp(bowl, t * t) + Vec3::Z * (18.0 * t * (1.0 - t)),
                        1.0 - 0.18 * t,
                    )
                }
                _ => (bowl, nest_food_scale(parrot.chewing)),
            };
            tf.translation = position;
            tf.scale = food.scale * scale;
        }
    }
}

fn draw_effects(parrots: Query<(&Parrot, &Transform)>, mut gizmos: Gizmos<ParrotEffects>) {
    for (parrot, transform) in &parrots {
        if let Action::Swipe {
            center,
            elapsed,
            side,
        } = parrot.action
        {
            let progress = (elapsed / 0.30).clamp(0.0, 1.0);
            let opacity = 1.0 - progress;
            let direction = parrot.heading.to_angle() - std::f32::consts::FRAC_PI_2;
            gizmos.circle_2d(
                center,
                SWIPE_RADIUS,
                Color::srgba(1.0, 0.68, 0.25, 0.76 * opacity),
            );
            for (offset, radius, length) in [
                (0.0, SWIPE_RADIUS + 3.0, 3.35),
                (-0.45, SWIPE_RADIUS - 5.0, 2.05),
            ] {
                let pose = Isometry2d::new(
                    center,
                    Rot2::radians(direction + side * (offset + progress * 0.8)),
                );
                gizmos.arc_2d(pose, length, radius, Color::srgba(1.0, 0.96, 0.72, opacity));
            }
            for angle in [-1.15, 0.0, 1.15] {
                let ray = Vec2::from_angle(parrot.heading.to_angle() + angle);
                let start = center + ray * (SWIPE_RADIUS + 15.0 * progress);
                gizmos.line_2d(
                    start,
                    start + ray * (8.0 * opacity),
                    Color::srgba(1.0, 0.86, 0.4, opacity),
                );
            }
        }
        if matches!(parrot.action, Action::Eat) {
            let since_peck = parrot.peck_elapsed - PECK_TIME * PECK_IMPACT;
            if (0.0..0.10).contains(&since_peck) {
                let center = transform.translation.truncate() + NEST_FOOD;
                let spread = 8.0 + 85.0 * since_peck;
                for angle in [0.25, 1.1, 2.1] {
                    let direction = Vec2::from_angle(angle);
                    let start = center + direction * spread;
                    gizmos.line_2d(
                        start,
                        start + direction * 3.0,
                        Color::srgba(1.0, 0.87, 0.52, 1.0 - since_peck * 10.0),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{
        config::AnimalKind,
        economy::{Bank, LifeLost},
        map::Path,
        projectile::{Projectile, kill_fruits},
    };

    fn setup() -> (App, Entity) {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Bank>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<crate::fruit_art::FruitArt>()
            .add_message::<crate::audio::PlaySfx>()
            .add_message::<crate::economy::MealFinished>()
            .add_message::<LifeLost>()
            .insert_resource(Path(vec![Vec2::new(-300.0, 0.0), Vec2::new(300.0, 0.0)]))
            .add_systems(PreStartup, model::prepare_assets)
            .add_systems(
                Update,
                (
                    move_fruits,
                    fly_and_fight,
                    tick_poison,
                    move_projectiles,
                    kill_fruits,
                )
                    .chain(),
            );
        let bird = app
            .world_mut()
            .spawn((
                Parrot::default(),
                AnimalKind::Parrot.info().base,
                Transform::default(),
            ))
            .id();
        (app, bird)
    }

    fn step(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(25));
            app.update();
        }
    }

    fn fruit(app: &mut App, kind: FruitKind, x: f32, y: f32) -> Entity {
        app.world_mut()
            .spawn((
                Fruit {
                    kind,
                    hp: kind.stats().hp,
                    next: 1,
                    progress: 300.0 + x,
                    slow: None,
                    poison: None,
                    pull: None,
                    meal: None,
                    constricted_by: None,
                    nest: None,
                    giraffe_pulls: Vec::new(),
                },
                Mesh2d::default(),
                Transform::from_xyz(x, y, 1.0),
            ))
            .id()
    }

    #[test]
    fn nest_protects_one_fruit_and_eating_waits_until_the_area_is_clear() {
        let (mut app, bird) = setup();
        let strawberry = fruit(&mut app, FruitKind::Strawberry, -26.0, 0.0);
        let grape = fruit(&mut app, FruitKind::Grape, 75.0, 0.0);
        app.world_mut()
            .get_mut::<Fruit>(grape)
            .unwrap()
            .apply_slow(0.0, 2.0);
        step(&mut app, 4);
        let stored = app.world().get::<Fruit>(strawberry).unwrap();
        assert_eq!(stored.nest.as_ref().unwrap().owner, bird);
        assert!(!stored.can_be_targeted() && !stored.can_be_held());
        assert!(app.world().get::<Mesh3d>(strawberry).is_some());

        app.world_mut()
            .get_mut::<Fruit>(strawberry)
            .unwrap()
            .apply_poison(20.0, 2.0);
        step(&mut app, 8);
        let parrot = app.world().get::<Parrot>(bird).unwrap();
        assert!(matches!(parrot.action, Action::Carry { elapsed, .. } if elapsed >= LIFT_TIME));
        let pose = app.world().get::<Transform>(strawberry).unwrap();
        let time = app.world().resource::<Time>().elapsed_secs();
        assert!(
            pose.translation
                .abs_diff_eq(model::food_in_beak(parrot, time, Vec3::ZERO, 12.0), 0.01)
        );
        for _ in 0..45 {
            step(&mut app, 1);
            if app
                .world()
                .get::<Transform>(strawberry)
                .unwrap()
                .translation
                == nest_food_position()
            {
                break;
            }
        }
        let pos = app
            .world()
            .get::<Transform>(strawberry)
            .unwrap()
            .translation;
        assert_eq!(pos.truncate(), NEST_FOOD);
        assert!(app.world().get::<Fruit>(grape).unwrap().can_be_targeted());
        assert_eq!(app.world().get::<Parrot>(bird).unwrap().chewing, 0.0);

        let mut bolt = Projectile::new(strawberry, &AnimalKind::Monkey.info().base);
        bolt.fallback_target = Some(pos.truncate());
        app.world_mut()
            .spawn((bolt, Transform::from_translation(pos)));
        let mut splash = Projectile::new(grape, &AnimalKind::Monkey.info().base);
        splash.splash = 160.0;
        splash.speed = 8_000.0;
        app.world_mut()
            .spawn((splash, Transform::from_translation(pos)));
        step(&mut app, 1);
        assert_eq!(app.world().get::<Fruit>(strawberry).unwrap().hp, 6.0);
        assert_eq!(app.world().get::<Fruit>(grape).unwrap().hp, 2.0);

        app.world_mut().despawn(grape);
        for _ in 0..40 {
            step(&mut app, 1);
            if matches!(app.world().get::<Parrot>(bird).unwrap().action, Action::Eat) {
                break;
            }
        }
        assert_eq!(app.world().get::<Parrot>(bird).unwrap().perch, 1.0);
        step(&mut app, 8);
        assert_eq!(app.world().get::<Fruit>(strawberry).unwrap().hp, 6.0);
        step(&mut app, 4);
        let stored = app.world().get::<Fruit>(strawberry).unwrap();
        assert_eq!(stored.hp, 5.0);
        assert!(app.world().get::<Transform>(strawberry).unwrap().scale.x < 0.82);
        step(&mut app, 90);
        assert!(app.world().get_entity(strawberry).is_err());
        assert_eq!(app.world().get::<Parrot>(bird).unwrap().stored, None);
        let world = app.world_mut();
        assert_eq!(world.query::<&Fruit>().iter(world).count(), 0);
    }

    #[test]
    fn flight_swipe_hits_larger_fruit_and_only_nearby_bystanders() {
        let (mut app, bird) = setup();
        let target = fruit(&mut app, FruitKind::Banana, 46.0, 0.0);
        let bystander = fruit(&mut app, FruitKind::Banana, 30.0, 0.0);
        let outside_swipe = fruit(&mut app, FruitKind::Banana, -15.0, 0.0);
        for _ in 0..35 {
            step(&mut app, 1);
            if matches!(
                app.world().get::<Parrot>(bird).unwrap().action,
                Action::Swipe { .. }
            ) {
                break;
            }
        }
        assert!(app.world().get::<Parrot>(bird).unwrap().stored.is_none());
        assert_eq!(app.world().get::<Fruit>(target).unwrap().hp, 8.5);
        assert_eq!(app.world().get::<Fruit>(bystander).unwrap().hp, 8.5);
        assert_eq!(app.world().get::<Fruit>(outside_swipe).unwrap().hp, 10.0);
    }

    #[test]
    fn selling_releases_a_fruit_back_to_its_pickup_point() {
        let (mut app, bird) = setup();
        let grape = fruit(&mut app, FruitKind::Grape, -26.0, 0.0);
        step(&mut app, 4);
        let stored = app.world().get::<Fruit>(grape).unwrap();
        let anchor = stored.nest.as_ref().unwrap().anchor;
        let progress = stored.progress;
        app.world_mut().despawn(bird);
        step(&mut app, 1);
        let released = app.world().get::<Fruit>(grape).unwrap();
        let tf = app.world().get::<Transform>(grape).unwrap();
        assert!(released.can_be_targeted() && released.can_be_held());
        assert!(released.progress > progress);
        assert_eq!(tf.scale, Vec3::ONE);
        assert!((tf.translation.truncate() - anchor - Vec2::new(2.75, 0.0)).length() < 0.001);
        assert!(app.world().get::<RenderLayers>(grape).is_none());
    }
}
