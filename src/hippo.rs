mod model;

use bevy::prelude::*;

use crate::{
    GameState,
    audio::{PlaySfx, Sfx},
    config::{AnimalKind, FruitKind, TowerStats},
    economy::Digestion,
    enemy::{Fruit, move_fruits},
    projectile::kill_fruits,
};

pub use model::{HippoAssets, spawn_model};

pub const BIG_BITE_MULTIPLIER: f32 = 2.0;
pub const BIG_BITE_RADIUS: f32 = 42.0;
const BIG_BITE_LOCK: f32 = 0.76;
const BIG_BITE_MOUTH_RADIUS: f32 = 21.0;

#[derive(Clone, Copy)]
struct Bite {
    start: f32,
    impact: f32,
    end: f32,
    big: bool,
}

const BITES: [Bite; 3] = [
    Bite {
        start: 0.0,
        impact: 0.19,
        end: 0.31,
        big: false,
    },
    Bite {
        start: 0.31,
        impact: 0.47,
        end: 0.60,
        big: false,
    },
    Bite {
        start: 0.60,
        impact: 0.94,
        end: 1.22,
        big: true,
    },
];

#[derive(Component)]
pub struct Hippo {
    cooldown: f32,
    combo: Option<Combo>,
    facing: Vec2,
}

impl Default for Hippo {
    fn default() -> Self {
        Self {
            cooldown: 0.0,
            combo: None,
            facing: Vec2::new(0.9, -0.44).normalize(),
        }
    }
}

impl Hippo {
    pub(crate) fn ready_to_drop(&self) -> bool {
        self.combo.is_none()
    }
}

#[derive(Clone, Copy)]
struct Combo {
    elapsed: f32,
    target: Option<Entity>,
    aim: Vec2,
    locked_bite: Option<Vec2>,
}

impl Combo {
    fn big_bite_center(self, range: f32) -> Vec2 {
        self.locked_bite.unwrap_or_else(|| {
            self.aim
                .clamp_length_max((range - BIG_BITE_RADIUS).max(0.0))
        })
    }
}
pub struct HippoPlugin;

impl Plugin for HippoPlugin {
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

fn fight(
    mut sfx: MessageWriter<PlaySfx>,
    time: Res<Time>,
    mut hippos: Query<(
        Entity,
        &Transform,
        &TowerStats,
        &mut Hippo,
        Option<&Digestion>,
    )>,
    mut fruits: Query<(Entity, &Transform, &mut Fruit)>,
) {
    let dt = time.delta_secs();
    for (owner, tf, stats, mut hippo, digestion) in &mut hippos {
        let origin = tf.translation.truncate();
        hippo.cooldown = (hippo.cooldown - dt).max(0.0);
        let Some(mut combo) = hippo.combo else {
            if hippo.cooldown <= 0.0
                && !digestion.is_some_and(Digestion::busy)
                && let Some((target, offset)) = bite_target(&fruits, None, origin, stats.range)
            {
                hippo.facing = offset.try_normalize().unwrap_or(hippo.facing);
                hippo.cooldown = stats.cooldown;
                hippo.combo = Some(Combo {
                    elapsed: 0.0,
                    target: Some(target),
                    aim: offset,
                    locked_bite: None,
                });
            }
            continue;
        };

        let next = combo.elapsed + dt;
        for bite in BITES {
            if next < bite.start || combo.elapsed >= bite.impact {
                continue;
            }
            if combo.locked_bite.is_none() {
                let target = bite_target(&fruits, combo.target, origin, stats.range);
                combo.target = target.map(|(entity, _)| entity);
                if let Some((_, offset)) = target {
                    combo.aim = offset;
                    hippo.facing = offset.try_normalize().unwrap_or(hippo.facing);
                }
                if bite.big && next >= BIG_BITE_LOCK {
                    combo.locked_bite = Some(combo.big_bite_center(stats.range));
                }
            }
            if next < bite.impact {
                break;
            }
            if bite.big {
                sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Hippo)));
                let center = origin + combo.big_bite_center(stats.range);
                let damage = stats.damage * BIG_BITE_MULTIPLIER;
                let in_mouth = fruits
                    .iter()
                    .filter(|(_, tf, fruit)| {
                        can_swallow(fruit, damage)
                            && tf.translation.truncate().distance_squared(center)
                                <= BIG_BITE_MOUTH_RADIUS.powi(2)
                    })
                    .min_by(|a, b| {
                        a.1.translation
                            .truncate()
                            .distance_squared(center)
                            .total_cmp(&b.1.translation.truncate().distance_squared(center))
                    })
                    .map(|(entity, _, _)| entity);
                for (entity, tf, mut fruit) in &mut fruits {
                    if fruit.can_be_targeted()
                        && tf.translation.truncate().distance_squared(center)
                            <= BIG_BITE_RADIUS.powi(2)
                    {
                        if in_mouth == Some(entity) {
                            fruit.swallow(owner, tf);
                        } else {
                            fruit.hp -= damage;
                        }
                    }
                }
            } else if let Some(target) = combo.target
                && let Ok((_, tf, mut fruit)) = fruits.get_mut(target)
            {
                if can_swallow(&fruit, stats.damage) {
                    sfx.write(PlaySfx(Sfx::Shoot(AnimalKind::Hippo)));
                    fruit.swallow(owner, tf);
                } else {
                    fruit.hp -= stats.damage;
                }
            }
        }

        combo.elapsed = next;
        hippo.combo = (next < BITES[2].end).then_some(combo);
    }
}

fn can_swallow(fruit: &Fruit, damage: f32) -> bool {
    fruit.kind <= FruitKind::Apple && fruit.hp <= damage && fruit.can_be_held()
}

fn bite_target(
    fruits: &Query<(Entity, &Transform, &mut Fruit)>,
    preferred: Option<Entity>,
    origin: Vec2,
    range: f32,
) -> Option<(Entity, Vec2)> {
    let within_reach = |tf: &Transform, fruit: &Fruit| {
        fruit.can_be_targeted()
            && tf.translation.truncate().distance_squared(origin) <= range * range
    };
    preferred
        .and_then(|entity| fruits.get(entity).ok())
        .filter(|(_, tf, fruit)| within_reach(tf, fruit))
        .or_else(|| {
            fruits
                .iter()
                .filter(|(_, tf, fruit)| within_reach(tf, fruit))
                .max_by(|a, b| a.2.progress.total_cmp(&b.2.progress))
        })
        .map(|(entity, tf, _)| (entity, tf.translation.truncate() - origin))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::config::{AnimalKind, FruitKind};

    #[test]
    fn the_big_bite_swallows_only_the_fruit_at_the_mouth() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlaySfx>()
            .add_systems(Update, fight);
        let center = Vec2::new(56.0, 0.0);
        let hippo = app
            .world_mut()
            .spawn((
                Hippo {
                    combo: Some(Combo {
                        elapsed: 0.91,
                        target: None,
                        aim: center,
                        locked_bite: Some(center),
                    }),
                    ..default()
                },
                AnimalKind::Hippo.info().base,
                Transform::default(),
            ))
            .id();
        let mut spawn = |point: Vec2| {
            app.world_mut()
                .spawn((
                    Fruit {
                        kind: FruitKind::Strawberry,
                        hp: 6.0,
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
                    Transform::from_translation(point.extend(1.0)),
                ))
                .id()
        };
        let mouth = spawn(center);
        let splash = spawn(center + Vec2::Y * 26.0);
        let extra = spawn(center + Vec2::Y * 8.0);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(50));
        app.update();
        assert_eq!(
            app.world().get::<Fruit>(mouth).unwrap().eaten_by(),
            Some(hippo)
        );
        for bystander in [extra, splash] {
            let fruit = app.world().get::<Fruit>(bystander).unwrap();
            assert_eq!(fruit.hp, 0.0);
            assert_eq!(fruit.eaten_by(), None);
        }
    }

    #[test]
    fn the_first_two_bites_hit_one_fruit_and_the_finisher_hits_the_marked_circle_once() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlaySfx>()
            .add_systems(Update, fight);
        app.world_mut().spawn((
            Hippo::default(),
            AnimalKind::Hippo.info().base,
            Transform::default(),
        ));
        let mut fruit = |x, y, progress, hp| {
            app.world_mut()
                .spawn((
                    Fruit {
                        kind: FruitKind::Apple,
                        hp,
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
                    Transform::from_xyz(x, y, 1.0),
                ))
                .id()
        };
        let first = fruit(62.0, 0.0, 40.0, 3.0);
        let second = fruit(55.0, 0.0, 35.0, 18.0);
        let nearby = fruit(63.0, 32.0, 25.0, 18.0);
        let close_to_tower = fruit(10.0, 0.0, 15.0, 18.0);
        let behind = fruit(-40.0, 0.0, 10.0, 18.0);
        let outside = fruit(104.0, 0.0, 60.0, 18.0);
        let tick = |app: &mut App, ms| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(ms));
            app.update();
        };
        let hp = |app: &App, entity| app.world().get::<Fruit>(entity).unwrap().hp;

        tick(&mut app, 0);
        tick(&mut app, 200);
        assert_eq!(hp(&app, first), 0.0);
        assert_eq!(hp(&app, second), 18.0);
        assert_eq!(hp(&app, nearby), 18.0);
        tick(&mut app, 300);
        assert_eq!(hp(&app, second), 15.0);
        assert_eq!(hp(&app, nearby), 18.0);
        tick(&mut app, 280);
        app.world_mut()
            .get_mut::<Transform>(second)
            .unwrap()
            .translation
            .y = 50.0;
        tick(&mut app, 180);
        tick(&mut app, 300);
        assert_eq!(hp(&app, second), 15.0);
        assert_eq!(hp(&app, nearby), 12.0);
        assert_eq!(hp(&app, close_to_tower), 18.0);
        assert_eq!(hp(&app, behind), 18.0);
        assert_eq!(hp(&app, outside), 18.0);
    }
}
