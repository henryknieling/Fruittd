mod model;

use bevy::prelude::*;

use crate::{
    GameState,
    audio::{PlaySfx, Sfx},
    config::{AnimalKind, TowerStats},
    enemy::{Fruit, move_fruits, tick_poison},
    projectile::kill_fruits,
};

pub use model::{SnakeAssets, spawn_model};

pub const GRIP_RANGE: f32 = 76.0;
pub const GRIP_COOLDOWN: f32 = 4.5;
const BITE_HIT: f32 = 0.19;
const BITE_END: f32 = 0.44;
const WRAP_TIME: f32 = 0.36;
const RELEASE_TIME: f32 = 0.30;

#[derive(Clone, Copy, Default)]
enum Action {
    #[default]
    Idle,
    Bite {
        target: Entity,
        aim: Vec2,
        elapsed: f32,
    },
    Wrap {
        target: Entity,
        aim: Vec2,
        radius: f32,
        elapsed: f32,
    },
    Squeeze {
        target: Entity,
        aim: Vec2,
        radius: f32,
        elapsed: f32,
        dps: f32,
    },
    Release {
        aim: Vec2,
        radius: f32,
        elapsed: f32,
    },
}

#[derive(Component)]
pub struct Snake {
    facing: Vec2,
    bite_cooldown: f32,
    grip_cooldown: f32,
    action: Action,
}

impl Default for Snake {
    fn default() -> Self {
        Self {
            facing: Vec2::new(0.94, -0.342),
            bite_cooldown: 0.0,
            grip_cooldown: 0.0,
            action: Action::Idle,
        }
    }
}

pub struct SnakePlugin;

impl Plugin for SnakePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, model::prepare_assets)
            .add_systems(
                Update,
                fight
                    .after(move_fruits)
                    .before(tick_poison)
                    .before(kill_fruits)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(Update, model::animate.after(fight));
    }
}

type Fruits<'w, 's> = Query<'w, 's, (Entity, &'static mut Fruit, &'static Transform)>;

fn target_in_range(
    fruits: &Fruits,
    origin: Vec2,
    range: f32,
    eligible: impl Fn(&Fruit) -> bool,
) -> Option<(Entity, Vec2, f32, bool)> {
    fruits
        .iter()
        .filter(|(_, fruit, tf)| {
            fruit.can_be_targeted()
                && eligible(fruit)
                && tf.translation.truncate().distance_squared(origin) <= range.powi(2)
        })
        .max_by(|a, b| a.1.progress.total_cmp(&b.1.progress))
        .map(|(entity, fruit, tf)| {
            (
                entity,
                tf.translation.truncate() - origin,
                fruit.kind.stats().radius,
                fruit.poison.is_some(),
            )
        })
}

fn fight(
    mut sfx: MessageWriter<PlaySfx>,
    time: Res<Time>,
    mut snakes: Query<(Entity, &Transform, &TowerStats, &mut Snake)>,
    mut fruits: Fruits,
) {
    let dt = time.delta_secs();
    for (owner, tf, stats, mut snake) in &mut snakes {
        let origin = tf.translation.truncate();
        snake.bite_cooldown = (snake.bite_cooldown - dt).max(0.0);
        snake.grip_cooldown = (snake.grip_cooldown - dt).max(0.0);
        snake.action = match snake.action {
            Action::Idle => {
                let grip = (snake.grip_cooldown <= 0.0)
                    .then(|| target_in_range(&fruits, origin, GRIP_RANGE, Fruit::can_be_held))
                    .flatten();
                if let Some((target, aim, radius, poisoned)) = grip
                    && (poisoned || snake.bite_cooldown > 0.0)
                {
                    snake.facing = aim.try_normalize().unwrap_or(snake.facing);
                    Action::Wrap {
                        target,
                        aim,
                        radius,
                        elapsed: 0.0,
                    }
                } else if snake.bite_cooldown <= 0.0
                    && let Some((target, aim, _, _)) =
                        target_in_range(&fruits, origin, stats.range, |fruit| fruit.meal.is_none())
                {
                    snake.bite_cooldown = stats.cooldown;
                    snake.facing = aim.try_normalize().unwrap_or(snake.facing);
                    Action::Bite {
                        target,
                        aim,
                        elapsed: 0.0,
                    }
                } else {
                    Action::Idle
                }
            }
            Action::Bite {
                mut target,
                mut aim,
                elapsed,
            } => {
                let next = elapsed + dt;
                if elapsed < BITE_HIT {
                    let current = fruits
                        .get(target)
                        .ok()
                        .filter(|(_, fruit, tf)| {
                            fruit.can_be_targeted()
                                && fruit.meal.is_none()
                                && tf.translation.truncate().distance_squared(origin)
                                    <= stats.range.powi(2)
                        })
                        .map(|(_, fruit, tf)| {
                            (
                                target,
                                tf.translation.truncate() - origin,
                                fruit.kind.stats().radius,
                                fruit.poison.is_some(),
                            )
                        })
                        .or_else(|| {
                            target_in_range(&fruits, origin, stats.range, |fruit| {
                                fruit.meal.is_none()
                            })
                        });
                    if let Some((entity, offset, _, _)) = current {
                        target = entity;
                        aim = offset;
                        snake.facing = offset.try_normalize().unwrap_or(snake.facing);
                        if next >= BITE_HIT
                            && let Ok((_, mut fruit, _)) = fruits.get_mut(target)
                        {
                            sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Snake)));
                            fruit.hp -= stats.damage;
                            if let Some((dps, secs)) = stats.poison {
                                fruit.apply_poison(dps, secs);
                            }
                            if let Some((factor, secs)) = stats.slow {
                                fruit.apply_slow(factor, secs);
                            }
                        }
                    }
                }
                if next < BITE_END {
                    Action::Bite {
                        target,
                        aim,
                        elapsed: next,
                    }
                } else {
                    Action::Idle
                }
            }
            Action::Wrap {
                target,
                mut aim,
                radius,
                elapsed,
            } => {
                let next = elapsed + dt;
                if let Ok((_, mut fruit, target_tf)) = fruits.get_mut(target)
                    && fruit.can_be_held()
                    && target_tf.translation.truncate().distance_squared(origin)
                        <= GRIP_RANGE.powi(2)
                {
                    aim = target_tf.translation.truncate() - origin;
                    snake.facing = aim.try_normalize().unwrap_or(snake.facing);
                    if next >= WRAP_TIME {
                        fruit.constricted_by = Some(owner);
                        let duration = 1.15 + radius * 0.15;
                        Action::Squeeze {
                            target,
                            aim,
                            radius,
                            elapsed: 0.0,
                            dps: fruit.hp / duration,
                        }
                    } else {
                        Action::Wrap {
                            target,
                            aim,
                            radius,
                            elapsed: next,
                        }
                    }
                } else {
                    Action::Release {
                        aim,
                        radius,
                        elapsed: 0.0,
                    }
                }
            }
            Action::Squeeze {
                target,
                aim,
                radius,
                elapsed,
                dps,
            } => {
                if let Ok((_, mut fruit, _)) = fruits.get_mut(target)
                    && fruit.hp > 0.0
                    && fruit.constricted_by == Some(owner)
                {
                    fruit.hp = (fruit.hp - dps * dt).max(0.0);
                    if fruit.hp > 0.0 {
                        snake.action = Action::Squeeze {
                            target,
                            aim,
                            radius,
                            elapsed: elapsed + dt,
                            dps,
                        };
                        continue;
                    }
                    fruit.constricted_by = None;
                }
                snake.grip_cooldown = GRIP_COOLDOWN;
                Action::Release {
                    aim,
                    radius,
                    elapsed: 0.0,
                }
            }
            Action::Release {
                aim,
                radius,
                elapsed,
            } => {
                let next = elapsed + dt;
                if next < RELEASE_TIME {
                    Action::Release {
                        aim,
                        radius,
                        elapsed: next,
                    }
                } else {
                    Action::Idle
                }
            }
        };
    }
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

    fn test_app() -> App {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Bank>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<crate::fruit_art::FruitArt>()
            .add_message::<crate::audio::PlaySfx>()
            .add_message::<crate::economy::MealFinished>()
            .add_message::<LifeLost>()
            .insert_resource(Path(vec![Vec2::new(200.0, 0.0), Vec2::new(-220.0, 0.0)]))
            .add_systems(
                Update,
                (move_fruits, fight, tick_poison, kill_fruits).chain(),
            );
        app
    }

    fn step(app: &mut App, millis: u64) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(millis));
        app.update();
    }

    fn spawn_snake(app: &mut App) -> Entity {
        app.world_mut()
            .spawn((
                Snake::default(),
                AnimalKind::Snake.info().base,
                Transform::default(),
            ))
            .id()
    }

    fn spawn_banana(app: &mut App) -> Entity {
        app.world_mut()
            .spawn((
                Fruit {
                    kind: FruitKind::Banana,
                    hp: 10.0,
                    next: 1,
                    progress: 139.0,
                    slow: None,
                    poison: None,
                    pull: None,
                    meal: None,
                    constricted_by: None,
                    nest: None,
                    giraffe_pulls: Vec::new(),
                },
                Transform::from_xyz(61.0, 0.0, 1.0),
            ))
            .id()
    }

    #[test]
    fn bite_applies_visible_poison_and_constriction_releases_the_next_layer() {
        let mut app = test_app();
        let snake = spawn_snake(&mut app);
        let banana = spawn_banana(&mut app);
        step(&mut app, 0);
        assert!(app.world().get::<Fruit>(banana).unwrap().poison.is_none());
        step(&mut app, 200);
        let fruit = app.world().get::<Fruit>(banana).unwrap();
        assert!(fruit.poison.is_some() && fruit.hp < 9.5);

        step(&mut app, 250);
        step(&mut app, 0);
        step(&mut app, 360);
        let fruit = app.world().get::<Fruit>(banana).unwrap();
        assert_eq!(fruit.constricted_by, Some(snake));
        let position = app.world().get::<Transform>(banana).unwrap().translation;
        let progress = fruit.progress;
        let world = app.world_mut();
        assert!(
            world
                .query::<&Text2d>()
                .iter(world)
                .any(|text| text.0.starts_with('-'))
        );

        step(&mut app, 350);
        let fruit = app.world().get::<Fruit>(banana).unwrap();
        assert!(fruit.hp > 0.0);
        assert_eq!(fruit.progress, progress);
        assert_eq!(
            app.world().get::<Transform>(banana).unwrap().translation,
            position
        );
        step(&mut app, 4000);
        assert!(app.world().get::<Fruit>(banana).is_none());
        let world = app.world_mut();
        let (child, fruit, tf) = world
            .query::<(Entity, &Fruit, &Transform)>()
            .single(world)
            .unwrap();
        assert_eq!(fruit.kind, FruitKind::Strawberry);
        assert!(fruit.constricted_by.is_none() && fruit.poison.is_none());
        assert_eq!(tf.translation, position);

        step(&mut app, 16);
        assert!(app.world().get::<Transform>(child).unwrap().translation.x < position.x);
    }

    #[test]
    fn fruit_resumes_its_route_when_a_snake_is_sold() {
        let mut app = test_app();
        let snake = spawn_snake(&mut app);
        let banana = spawn_banana(&mut app);
        app.world_mut()
            .get_mut::<Fruit>(banana)
            .unwrap()
            .constricted_by = Some(snake);
        step(&mut app, 100);
        assert_eq!(
            app.world().get::<Transform>(banana).unwrap().translation.x,
            61.0
        );
        app.world_mut().despawn(snake);
        step(&mut app, 100);
        assert!(
            app.world()
                .get::<Fruit>(banana)
                .unwrap()
                .constricted_by
                .is_none()
        );
        assert!(app.world().get::<Transform>(banana).unwrap().translation.x < 61.0);
    }
}
