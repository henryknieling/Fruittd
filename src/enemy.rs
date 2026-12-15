use bevy::{
    camera::visibility::{RenderLayers, VisibilitySystems},
    prelude::*,
};

use crate::{
    GameEntity, GameState,
    config::FruitKind,
    economy::{FloatingText, LifeLost},
    fruit_art::FruitArt,
    map::{Path, PathPoint},
};

#[derive(Component)]
pub struct Fruit {
    pub kind: FruitKind,
    pub hp: f32,
    /// Index of the next waypoint.
    pub next: usize,
    /// Distance travelled (for "furthest along" targeting).
    pub progress: f32,
    pub slow: Option<(f32, Timer)>,
    pub poison: Option<Poison>,
    pub pull: Option<FruitPull>,
    pub meal: Option<FruitMeal>,
    pub constricted_by: Option<Entity>,
    pub nest: Option<NestFruit>,
    pub giraffe_pulls: Vec<Entity>,
}

pub struct NestFruit {
    pub owner: Entity,
    pub anchor: Vec2,
    pub scale: Vec3,
    pub start_hp: f32,
}

pub struct Poison {
    dps: f32,
    remaining: f32,
    pulse_elapsed: f32,
    pulse_damage: f32,
}

const POISON_PULSE: f32 = 0.5;

pub struct FruitMeal {
    pub owner: Entity,
    pub anchor: Vec2,
    pub scale: Vec3,
    start_hp: f32,
    pub eaten: bool,
}

pub struct FruitPull {
    pub tower: Entity,
    pub landing: PathPoint,
    pub speed: f32,
}

impl Fruit {
    pub fn can_be_targeted(&self) -> bool {
        self.hp > 0.0 && self.nest.is_none()
    }

    pub fn can_be_held(&self) -> bool {
        self.can_be_targeted()
            && self.pull.is_none()
            && self.meal.is_none()
            && self.constricted_by.is_none()
    }

    pub fn begin_meal(&mut self, owner: Entity, tf: &Transform) {
        self.meal = Some(FruitMeal {
            owner,
            anchor: tf.translation.truncate(),
            scale: tf.scale,
            start_hp: self.hp,
            eaten: false,
        });
    }

    pub fn swallow(&mut self, owner: Entity, tf: &Transform) {
        self.begin_meal(owner, tf);
        self.meal.as_mut().unwrap().eaten = true;
        self.hp = 0.0;
    }

    pub fn eaten_by(&self) -> Option<Entity> {
        if self.hp > 0.0 {
            return None;
        }
        self.nest.as_ref().map(|nest| nest.owner).or_else(|| {
            self.meal
                .as_ref()
                .filter(|meal| meal.eaten)
                .map(|meal| meal.owner)
        })
    }

    pub fn chew(&mut self, tf: &mut Transform, before: f32, after: f32) -> bool {
        let Some(meal) = &mut self.meal else {
            return true;
        };
        tf.scale = meal.scale * (1.0 - 0.94 * after);
        self.hp -= meal.start_hp * (after - before);
        meal.eaten = after >= 1.0 || self.hp <= 0.0;
        if meal.eaten {
            self.hp = 0.0;
        }
        meal.eaten
    }

    pub fn apply_slow(&mut self, factor: f32, secs: f32) {
        let stronger = self.slow.as_ref().is_none_or(|(f, _)| factor <= *f);
        if stronger {
            self.slow = Some((factor, Timer::from_seconds(secs, TimerMode::Once)));
        }
    }

    pub fn apply_poison(&mut self, dps: f32, secs: f32) {
        let poison = self.poison.get_or_insert(Poison {
            dps,
            remaining: secs,
            pulse_elapsed: 0.0,
            pulse_damage: 0.0,
        });
        if dps >= poison.dps {
            poison.dps = dps;
            poison.remaining = poison.remaining.max(secs);
        }
    }
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                move_fruits,
                tick_poison
                    .after(move_fruits)
                    .before(crate::projectile::kill_fruits),
                draw_poison
                    .after(tick_poison)
                    .after(crate::projectile::kill_fruits),
            )
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(
            PostUpdate,
            hide_2d_art_while_carried.before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

pub fn spawn_fruit(
    commands: &mut Commands,
    art: &FruitArt,
    kind: FruitKind,
    pos: Vec2,
    next: usize,
    progress: f32,
) {
    let s = kind.stats();
    let fruit = commands
        .spawn((
            GameEntity,
            Fruit {
                kind,
                hp: s.hp,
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
            Mesh2d(art.carry_mesh(kind)),
            Transform::from_translation(pos.extend(1.0)),
            Visibility::Inherited,
        ))
        .id();
    art.attach(commands, fruit, kind);
}

fn hide_2d_art_while_carried(
    fruits: Query<(&Children, Has<Mesh3d>), With<Fruit>>,
    mut parts: Query<&mut Visibility, With<Mesh2d>>,
) {
    for (children, carried) in &fruits {
        let wanted = if carried {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        for child in children.iter() {
            if let Ok(mut visibility) = parts.get_mut(child) {
                visibility.set_if_neq(wanted);
            }
        }
    }
}

pub(crate) fn move_fruits(
    mut commands: Commands,
    time: Res<Time>,
    path: Res<Path>,
    mut lost: MessageWriter<LifeLost>,
    mut q: Query<(Entity, &mut Fruit, &mut Transform, Option<&Mesh3d>)>,
    meal_owners: Query<
        (),
        Or<(
            With<crate::elephant::Elephant>,
            With<crate::monkey::Monkey>,
            With<crate::giraffe::Giraffe>,
        )>,
    >,
    snakes: Query<(), With<crate::snake::Snake>>,
    parrots: Query<(), With<crate::parrot::Parrot>>,
) {
    for (e, mut fruit, mut tf, mesh) in &mut q {
        let mut factor = 1.0;
        if let Some((f, timer)) = &mut fruit.slow {
            factor = *f;
            if timer.tick(time.delta()).is_finished() {
                fruit.slow = None;
            }
        }
        if fruit.hp <= 0.0 {
            continue;
        }
        if let Some(owner) = fruit.constricted_by {
            if snakes.contains(owner) {
                continue;
            }
            fruit.constricted_by = None;
        }
        if let Some((owner_alive, anchor, scale)) = fruit
            .nest
            .as_ref()
            .map(|nest| (parrots.contains(nest.owner), nest.anchor, nest.scale))
            .or_else(|| {
                fruit
                    .meal
                    .as_ref()
                    .map(|meal| (meal_owners.contains(meal.owner), meal.anchor, meal.scale))
            })
        {
            if owner_alive {
                continue;
            }
            tf.translation = anchor.extend(1.0);
            tf.scale = scale;
            fruit.meal = None;
            fruit.nest = None;
            if mesh.is_some() {
                commands
                    .entity(e)
                    .remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>, RenderLayers)>();
            }
        }
        let mut seconds = time.delta_secs();
        if let Some(pull) = &fruit.pull {
            let pos = tf.translation.truncate();
            let landing = pull.landing;
            let time_to_land = pos.distance(landing.position) / pull.speed;
            if seconds < time_to_land {
                tf.translation = pos
                    .move_towards(landing.position, pull.speed * seconds)
                    .extend(1.0);
                continue;
            }
            tf.translation = landing.position.extend(1.0);
            fruit.next = landing.next;
            fruit.progress = landing.progress;
            fruit.pull = None;
            seconds -= time_to_land;
        }
        let mut step = fruit.kind.stats().speed * factor * seconds;
        fruit.progress += step;
        while step > 0.0 {
            let Some(&target) = path.0.get(fruit.next) else {
                lost.write(LifeLost {
                    amount: fruit.kind.stats().damage,
                    pos: tf.translation.truncate(),
                });
                commands.entity(e).despawn();
                break;
            };
            let pos = tf.translation.truncate();
            let dist = pos.distance(target);
            if dist <= step {
                tf.translation = target.extend(1.0);
                step -= dist;
                fruit.next += 1;
            } else {
                tf.translation += ((target - pos).normalize() * step).extend(0.0);
                step = 0.0;
            }
        }
    }
}

pub(crate) fn tick_poison(
    mut commands: Commands,
    time: Res<Time>,
    mut fruits: Query<(&mut Fruit, &Transform)>,
) {
    for (mut fruit, tf) in &mut fruits {
        if !fruit.can_be_targeted() {
            continue;
        }
        let Some(mut poison) = fruit.poison.take() else {
            continue;
        };
        let step = time.delta_secs().min(poison.remaining);
        let damage = (poison.dps * step).min(fruit.hp);
        fruit.hp -= damage;
        poison.remaining -= step;
        poison.pulse_elapsed += step;
        poison.pulse_damage += damage;
        let finished = poison.remaining <= 0.0 || fruit.hp <= 0.0;
        if (poison.pulse_elapsed >= POISON_PULSE || finished) && poison.pulse_damage > 0.0 {
            let label = format!("-{:.1}", poison.pulse_damage).replace('.', ",");
            let offset = Vec2::new(0.0, fruit.kind.stats().radius + 12.0);
            commands.spawn((
                GameEntity,
                FloatingText(Timer::from_seconds(0.55, TimerMode::Once)),
                Text2d::new(label),
                TextFont::from_font_size(15.0),
                TextColor(Color::srgb(0.78, 1.0, 0.39)),
                Transform::from_translation((tf.translation.truncate() + offset).extend(9.0)),
            ));
            poison.pulse_elapsed = 0.0;
            poison.pulse_damage = 0.0;
        }
        fruit.poison = (!finished).then_some(poison);
    }
}

fn draw_poison(time: Res<Time>, fruits: Query<(&Fruit, &Transform)>, mut gizmos: Gizmos) {
    for (fruit, tf) in &fruits {
        if !fruit.can_be_targeted() {
            continue;
        }
        let Some(poison) = &fruit.poison else {
            continue;
        };
        let center = tf.translation.truncate();
        let radius = fruit.kind.stats().radius * tf.scale.x;
        let flash = (1.0 - poison.pulse_elapsed / 0.22).clamp(0.0, 1.0);
        gizmos.circle_2d(center, radius + 3.0, Color::srgba(0.72, 1.0, 0.28, 0.88));
        if flash > 0.0 {
            gizmos.circle_2d(
                center,
                radius + 5.0 + (1.0 - flash) * 9.0,
                Color::srgba(0.76, 1.0, 0.41, flash * 0.87),
            );
        }
        for index in 0..3 {
            let phase = time.elapsed_secs() * 2.2 + index as f32 * std::f32::consts::TAU / 3.0;
            let offset = Vec2::from_angle(phase) * (radius + 7.0);
            gizmos.circle_2d(center + offset, 1.5, Color::srgb(0.69, 0.96, 0.32));
        }
    }
}
