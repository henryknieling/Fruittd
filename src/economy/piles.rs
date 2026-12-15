use std::collections::VecDeque;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::{Bank, FloatingText, MealFinished};
use crate::{
    GameEntity,
    config::FruitKind,
    elephant::Elephant,
    giraffe::Giraffe,
    hippo::Hippo,
    map::{HEIGHT, HUD_HEIGHT, PATH_WIDTH, Path, SHOP_HEIGHT, SIDEBAR_WIDTH, WIDTH, WaterAreas},
    monkey::Monkey,
    parrot::Parrot,
    tower::{TOWER_SIZE, Tower, cursor_world_pos},
    tower_models::{joint, mesh},
    view::MainCamera,
};

const CLICK_RADIUS: f32 = 19.0;
const PILE_SPACING: f32 = 36.0;
const RELEASE_TIME: f32 = 0.26;
const GESTURE_TIME: f32 = 0.65;
const FALL_TIME: f32 = 0.34;
const BOUNCE_TIME: f32 = 0.21;
const PILE_BOUNDS: Rect = Rect {
    min: Vec2::new(
        -WIDTH / 2.0 + CLICK_RADIUS,
        -HEIGHT / 2.0 + SHOP_HEIGHT + CLICK_RADIUS,
    ),
    max: Vec2::new(
        WIDTH / 2.0 - SIDEBAR_WIDTH - CLICK_RADIUS,
        HEIGHT / 2.0 - HUD_HEIGHT - CLICK_RADIUS,
    ),
};

#[derive(Component, Default)]
pub(crate) struct Digestion {
    pub(crate) food: u32,
    value: u32,
    largest: Option<FruitKind>,
    queued: VecDeque<Entity>,
    gesture: Option<Gesture>,
}

struct Gesture {
    pile: Entity,
    elapsed: f32,
}

impl Digestion {
    fn add_meal(&mut self, fruit: FruitKind, capacity: u32) -> Option<(FruitKind, u32)> {
        self.food += fruit.food_weight();
        self.value += fruit.stats().reward + 1;
        self.largest = self.largest.max(Some(fruit));
        if self.food < capacity {
            return None;
        }
        self.food = 0;
        Some((
            self.largest.take().unwrap(),
            std::mem::take(&mut self.value),
        ))
    }

    pub(crate) fn busy(&self) -> bool {
        self.gesture.is_some() || !self.queued.is_empty()
    }
}

#[derive(Component)]
pub(crate) struct RumpRig {
    owner: Entity,
    body: Entity,
    front: Vec3,
    rear: Vec3,
    backward: Vec3,
    axis: Vec3,
    angle: f32,
}

impl RumpRig {
    pub(crate) fn forward_z(
        owner: Entity,
        body: Entity,
        front: Vec3,
        rear: Vec3,
        angle: f32,
    ) -> Self {
        Self {
            owner,
            body,
            front,
            rear,
            backward: Vec3::NEG_Z,
            axis: Vec3::X,
            angle,
        }
    }

    pub(crate) fn forward_x(
        owner: Entity,
        body: Entity,
        front: Vec3,
        rear: Vec3,
        angle: f32,
    ) -> Self {
        Self {
            owner,
            body,
            front,
            rear,
            backward: Vec3::NEG_X,
            axis: Vec3::NEG_Z,
            angle,
        }
    }
}

enum PileStage {
    Waiting {
        owner: Entity,
        fallback: Vec3,
        backward: Vec2,
    },
    Falling {
        start: Vec3,
        elapsed: f32,
    },
    Landed {
        elapsed: f32,
    },
}

#[derive(Component)]
pub(crate) struct Pile {
    fruit: FruitKind,
    value: u32,
    visual: Entity,
    label: Entity,
    dust: [Entity; 3],
    stage: PileStage,
}

#[derive(Resource)]
pub(super) struct PileAssets {
    smooth: Handle<Mesh>,
    faceted: Handle<Mesh>,
    shadow: Handle<StandardMaterial>,
    accent: Handle<StandardMaterial>,
    dust: Handle<StandardMaterial>,
    surfaces: [(Handle<StandardMaterial>, Handle<StandardMaterial>); 6],
}

const PALETTE: [([f32; 3], [f32; 3]); 6] = [
    ([0.35, 0.17, 0.35], [0.61, 0.34, 0.62]),
    ([0.43, 0.16, 0.21], [0.73, 0.30, 0.34]),
    ([0.50, 0.28, 0.09], [0.82, 0.57, 0.21]),
    ([0.36, 0.27, 0.11], [0.58, 0.68, 0.26]),
    ([0.52, 0.30, 0.13], [0.87, 0.66, 0.33]),
    ([0.16, 0.32, 0.18], [0.32, 0.61, 0.33]),
];

pub(super) fn prepare_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shadow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.10, 0.063, 0.04, 0.31),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let accent = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.82, 0.38),
        unlit: true,
        ..default()
    });
    let dust = materials.add(StandardMaterial {
        base_color: Color::srgb(0.83, 0.72, 0.48),
        unlit: true,
        ..default()
    });
    let mut surface = |[r, g, b]: [f32; 3]| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: 0.79,
            ..default()
        })
    };
    commands.insert_resource(PileAssets {
        smooth: meshes.add(Sphere::new(1.0).mesh().uv(18, 12)),
        faceted: meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap()),
        shadow,
        accent,
        dust,
        surfaces: PALETTE.map(|(base, top)| (surface(base), surface(top))),
    });
}

pub(super) fn queue_piles(
    mut commands: Commands,
    mut meals: MessageReader<MealFinished>,
    mut eaters: Query<(&Tower, &Transform, &mut Digestion)>,
    assets: Res<PileAssets>,
) {
    for meal in meals.read() {
        let Ok((tower, tf, mut digestion)) = eaters.get_mut(meal.owner) else {
            continue;
        };
        if let Some((fruit, value)) = tower
            .kind
            .digestion_capacity()
            .and_then(|capacity| digestion.add_meal(meal.kind, capacity))
        {
            let pile = spawn_pile(
                &mut commands,
                &assets,
                meal.owner,
                tf.translation,
                fruit,
                value,
            );
            digestion.queued.push_back(pile);
        }
    }
}

pub(super) fn advance_gestures(
    time: Res<Time>,
    mut eaters: Query<(
        &mut Digestion,
        Option<&Monkey>,
        Option<&Hippo>,
        Option<&Giraffe>,
        Option<&Elephant>,
        Option<&Parrot>,
    )>,
) {
    for (mut digestion, monkey, hippo, giraffe, elephant, parrot) in &mut eaters {
        if let Some(gesture) = &mut digestion.gesture {
            if gesture.elapsed < GESTURE_TIME {
                gesture.elapsed = (gesture.elapsed + time.delta_secs()).min(GESTURE_TIME);
                continue;
            }
            digestion.gesture = None;
        }
        if !digestion.queued.is_empty()
            && monkey.is_none_or(Monkey::ready_to_drop)
            && hippo.is_none_or(Hippo::ready_to_drop)
            && giraffe.is_none_or(Giraffe::ready_to_drop)
            && elephant.is_none_or(Elephant::ready_to_drop)
            && parrot.is_none_or(Parrot::ready_to_drop)
            && let Some(pile) = digestion.queued.pop_front()
        {
            digestion.gesture = Some(Gesture { pile, elapsed: 0.0 });
        }
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn lift_rumps(
    eaters: Query<&Digestion>,
    bodies: Query<&Transform, Without<RumpRig>>,
    mut rigs: Query<(&RumpRig, &mut Transform)>,
) {
    for (rig, mut tf) in &mut rigs {
        let elapsed = eaters
            .get(rig.owner)
            .ok()
            .and_then(|eater| eater.gesture.as_ref())
            .map_or(0.0, |gesture| gesture.elapsed);
        let lift = ease(elapsed / 0.21) * (1.0 - ease((elapsed - 0.34) / (GESTURE_TIME - 0.34)));
        let Ok(body) = bodies.get(rig.body) else {
            continue;
        };
        let pivot = body.transform_point(rig.front);
        let rotation = Quat::from_axis_angle(body.rotation * rig.axis, rig.angle * lift);
        tf.set_if_neq(
            Transform::from_translation(pivot - rotation * pivot).with_rotation(rotation),
        );
    }
}

pub(super) fn release_piles(
    rigs: Query<(&RumpRig, &Transform), Without<Pile>>,
    bodies: Query<&Transform, Without<Pile>>,
    towers: Query<&Transform, (With<Tower>, Without<Pile>)>,
    eaters: Query<&Digestion>,
    mut piles: Query<(Entity, &mut Transform, &mut Pile, &mut Visibility)>,
    path: Res<Path>,
    water: Res<WaterAreas>,
) {
    if !piles
        .iter()
        .any(|(_, _, pile, _)| matches!(pile.stage, PileStage::Waiting { .. }))
    {
        return;
    }
    let mut occupied: Vec<_> = piles
        .iter()
        .filter(|(_, _, pile, _)| !matches!(pile.stage, PileStage::Waiting { .. }))
        .map(|(_, tf, _, _)| tf.translation.truncate())
        .collect();
    for (entity, mut tf, mut pile, mut visibility) in &mut piles {
        let PileStage::Waiting {
            owner,
            mut fallback,
            mut backward,
        } = pile.stage
        else {
            continue;
        };
        if let Ok(tower_tf) = towers.get(owner)
            && let Some((rig, pose)) = rigs.iter().find(|(rig, _)| rig.owner == owner)
            && let Ok(body) = bodies.get(rig.body)
        {
            fallback =
                tower_tf.transform_point(pose.transform_point(body.transform_point(rig.rear)));
            backward = (tower_tf.rotation * pose.rotation * body.rotation * rig.backward)
                .truncate()
                .try_normalize()
                .unwrap_or(backward);
            pile.stage = PileStage::Waiting {
                owner,
                fallback,
                backward,
            };
        }
        if let Ok(digestion) = eaters.get(owner)
            && !digestion
                .gesture
                .as_ref()
                .is_some_and(|gesture| gesture.pile == entity && gesture.elapsed >= RELEASE_TIME)
        {
            continue;
        }
        let start = fallback;
        let outlet = start.truncate();
        let candidates = [23.0, 35.0, 51.0, 70.0].into_iter().flat_map(|distance| {
            [0.0_f32, 24.0, -24.0, 49.0, -49.0, 73.0, -73.0]
                .into_iter()
                .map(move |angle| {
                    outlet + Vec2::from_angle(angle.to_radians()).rotate(backward) * distance
                })
        });
        let clamp = |pos: Vec2| pos.clamp(PILE_BOUNDS.min, PILE_BOUNDS.max);
        let unoccupied = |pos: Vec2| {
            towers
                .iter()
                .all(|t| t.translation.truncate().distance(pos) >= TOWER_SIZE / 2.0 + CLICK_RADIUS)
                && occupied.iter().all(|&p| p.distance(pos) >= PILE_SPACING)
        };
        let position = candidates
            .clone()
            .find(|&pos| {
                PILE_BOUNDS.contains(pos)
                    && unoccupied(pos)
                    && !water.overlaps(pos, CLICK_RADIUS)
                    && path.distance_to(pos) > PATH_WIDTH / 2.0 + CLICK_RADIUS
            })
            .or_else(|| {
                candidates
                    .clone()
                    .find(|&pos| PILE_BOUNDS.contains(pos) && unoccupied(pos))
            })
            .or_else(|| candidates.clone().map(clamp).find(|&pos| unoccupied(pos)))
            .or_else(|| candidates.clone().find(|&pos| PILE_BOUNDS.contains(pos)))
            .unwrap_or_else(|| clamp(outlet + backward * 35.0));
        tf.translation = position.extend(7.0);
        occupied.push(position);
        pile.stage = PileStage::Falling {
            start,
            elapsed: 0.0,
        };
        *visibility = Visibility::Inherited;
    }
}

fn spawn_pile(
    commands: &mut Commands,
    assets: &PileAssets,
    owner: Entity,
    fallback: Vec3,
    fruit: FruitKind,
    value: u32,
) -> Entity {
    let root = commands
        .spawn((
            GameEntity,
            Transform::from_translation(fallback),
            Visibility::Hidden,
        ))
        .id();
    mesh(
        commands,
        root,
        &assets.smooth,
        &assets.shadow,
        Transform::from_xyz(0.0, -3.2, 0.0).with_scale(Vec3::new(15.7, 9.5, 0.12)),
    );
    let visual = joint(
        commands,
        root,
        Transform::from_xyz(0.0, 0.0, 3.0).with_scale(Vec3::splat(0.3)),
    );
    let (base, top) = &assets.surfaces[fruit as usize];
    let pieces: &[([f32; 3], [f32; 3], f32)] = match fruit {
        FruitKind::Grape => &[
            ([-6.0, -1.5, 2.0], [8.2, 6.2, 4.5], -0.22),
            ([6.4, -2.0, 2.7], [7.6, 5.7, 5.0], 0.24),
            ([0.0, 4.0, 5.8], [7.1, 6.9, 5.4], 0.0),
        ],
        FruitKind::Strawberry => &[
            ([0.0, -2.2, 1.5], [13.2, 7.7, 4.0], 0.0),
            ([1.2, 0.0, 5.0], [9.4, 6.7, 5.4], -0.34),
            ([2.1, 5.0, 8.2], [4.1, 5.7, 4.0], -0.38),
        ],
        FruitKind::Banana => &[
            ([-4.0, -1.3, 2.4], [11.4, 5.9, 4.1], -0.45),
            ([6.5, -0.5, 3.7], [9.9, 5.4, 4.7], 0.48),
            ([4.9, 5.0, 6.1], [6.9, 4.7, 4.6], 1.02),
        ],
        FruitKind::Apple => &[
            ([0.0, -1.6, 2.0], [13.9, 8.3, 4.4], 0.0),
            ([-1.2, 1.6, 5.3], [10.2, 7.9, 4.9], 0.19),
            ([-2.8, 4.7, 8.7], [5.0, 4.7, 4.0], 0.12),
        ],
        FruitKind::Pineapple => &[
            ([-5.8, -0.8, 2.7], [10.8, 7.8, 5.4], 0.47),
            ([6.2, 0.4, 3.6], [9.3, 6.8, 5.0], -0.20),
            ([2.7, 4.6, 6.8], [6.3, 6.2, 5.4], 0.12),
        ],
        FruitKind::Watermelon => &[
            ([0.0, -2.2, 1.9], [17.0, 7.2, 4.9], 0.13),
            ([-1.5, 1.8, 5.3], [14.5, 6.3, 5.7], 0.13),
            ([1.1, 6.0, 7.9], [9.6, 5.1, 4.5], 0.3),
        ],
    };
    for (index, &(offset, size, angle)) in pieces.iter().enumerate() {
        let geometry = if fruit == FruitKind::Pineapple {
            &assets.faceted
        } else {
            &assets.smooth
        };
        mesh(
            commands,
            visual,
            geometry,
            if index == 2 { top } else { base },
            Transform::from_translation(offset.into())
                .with_rotation(Quat::from_rotation_z(angle))
                .with_scale(size.into()),
        );
    }
    mesh(
        commands,
        visual,
        &assets.faceted,
        &assets.accent,
        Transform::from_xyz(10.0, 7.4, 9.8).with_scale(Vec3::new(2.4, 3.6, 1.7)),
    );
    let label = commands
        .spawn((
            Text2d::new(format!("{value}$")),
            TextFont::from_font_size(15.0),
            TextColor(Color::srgb(1.0, 0.91, 0.51)),
            Transform::from_xyz(0.0, 23.0, 1.0),
            Visibility::Hidden,
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    let dust = [0; 3].map(|_| {
        mesh(
            commands,
            root,
            &assets.smooth,
            &assets.dust,
            Transform::from_xyz(0.0, 0.0, 1.0).with_scale(Vec3::splat(0.001)),
        )
    });
    commands.entity(root).insert(Pile {
        fruit,
        value,
        visual,
        label,
        dust,
        stage: PileStage::Waiting {
            owner,
            fallback,
            backward: Vec2::new(0.8, -0.6),
        },
    });
    root
}

pub(super) fn animate_piles(
    time: Res<Time>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    camera: Option<Single<(&Camera, &GlobalTransform), With<MainCamera>>>,
    mut piles: Query<(Entity, &Transform, &mut Pile)>,
    mut visuals: Query<&mut Transform, Without<Pile>>,
    mut labels: Query<(&mut Text2d, &mut Visibility)>,
) {
    let cursor = window
        .zip(camera)
        .and_then(|(window, camera)| cursor_world_pos(&window, *camera));
    let hover = cursor.and_then(|point| closest_pile(piles.iter(), point));
    for (entity, root, mut pile) in &mut piles {
        let hovered = hover == Some(entity);
        let (position, shape, bounce) = match pile.stage {
            PileStage::Waiting { .. } => continue,
            PileStage::Falling { start, elapsed } => {
                let elapsed = elapsed + time.delta_secs();
                if elapsed >= FALL_TIME {
                    pile.stage = PileStage::Landed { elapsed: 0.0 };
                } else {
                    pile.stage = PileStage::Falling { start, elapsed };
                }
                let t = (elapsed / FALL_TIME).min(1.0);
                let arc = 4.0 * t * (1.0 - t);
                let ground = root.translation + Vec3::Z * 3.0;
                let position = start.lerp(ground, t) + Vec3::new(0.0, 14.0, 13.0) * arc;
                (
                    position - root.translation,
                    Vec3::splat(0.59 + 0.41 * t),
                    0.0,
                )
            }
            PileStage::Landed { elapsed } => {
                let elapsed = (elapsed + time.delta_secs()).min(BOUNCE_TIME);
                pile.stage = PileStage::Landed { elapsed };
                let t = elapsed / BOUNCE_TIME;
                let hop = (t * std::f32::consts::PI).sin()
                    / (1.0 + 0.10 * pile.fruit.food_weight() as f32);
                let squash = (1.0 - t * 5.0).max(0.0);
                (
                    Vec3::new(0.0, 4.5 * hop, 3.0 + 5.0 * hop),
                    Vec3::new(
                        1.0 + 0.20 * squash,
                        1.0 - 0.16 * squash,
                        1.0 - 0.38 * squash,
                    ),
                    t,
                )
            }
        };
        if let Ok(mut tf) = visuals.get_mut(pile.visual) {
            tf.translation = position;
            tf.scale = shape * if hovered { 1.12 } else { 1.0 };
        }
        for (entity, direction) in pile.dust.into_iter().zip([
            Vec2::new(-1.0, -0.24),
            Vec2::new(1.0, -0.42),
            Vec2::new(0.2, 1.0),
        ]) {
            if let Ok(mut tf) = visuals.get_mut(entity) {
                let size = (std::f32::consts::PI * bounce).sin().max(0.0);
                tf.translation = (direction * (9.0 + 15.0 * bounce)).extend(1.0 + 2.0 * size);
                tf.scale = Vec3::new(3.1, 2.1, 1.5) * size.max(0.001);
            }
        }
        if let Ok((mut label, mut visibility)) = labels.get_mut(pile.label) {
            *visibility = if hovered {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if hovered {
                label.0 = format!("{}$", pile.value);
            }
        }
    }
}

fn closest_pile<'a>(
    piles: impl Iterator<Item = (Entity, &'a Transform, &'a Pile)>,
    point: Vec2,
) -> Option<Entity> {
    piles
        .filter(|(_, _, pile)| pile.value > 0 && matches!(pile.stage, PileStage::Landed { .. }))
        .map(|(entity, tf, _)| (entity, tf.translation.truncate().distance_squared(point)))
        .filter(|(_, distance)| *distance <= CLICK_RADIUS.powi(2))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

pub(crate) fn claim_pile(
    commands: &mut Commands,
    bank: &mut Bank,
    piles: &mut Query<(Entity, &Transform, &mut Pile)>,
    point: Vec2,
) -> bool {
    let Some(entity) = closest_pile(piles.iter(), point) else {
        return false;
    };
    let (_, tf, mut pile) = piles.get_mut(entity).unwrap();
    let value = std::mem::take(&mut pile.value);
    bank.money += value;
    commands.entity(entity).despawn();
    commands.spawn((
        GameEntity,
        FloatingText(Timer::from_seconds(0.95, TimerMode::Once)),
        Text2d::new(format!("+{value}$")),
        TextFont::from_font_size(20.0),
        TextColor(Color::srgb(1.0, 0.86, 0.32)),
        Transform::from_translation(tf.translation + Vec3::Y * 12.0),
        Pickable::IGNORE,
    ));
    true
}

#[cfg(test)]
mod tests {
    use std::{f32::consts::FRAC_PI_2, time::Duration};

    use super::*;
    use crate::{config::AnimalKind, enemy::Fruit, projectile::kill_fruits};

    fn setup() -> App {
        let mut app = App::new();
        app.init_resource::<Bank>()
            .init_resource::<Time>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<WaterAreas>()
            .insert_resource(Path(vec![
                Vec2::new(-200.0, 100.0),
                Vec2::new(200.0, 100.0),
            ]))
            .init_resource::<crate::fruit_art::FruitArt>()
            .add_message::<crate::audio::PlaySfx>()
            .add_message::<MealFinished>()
            .add_systems(PreStartup, prepare_assets)
            .add_systems(Update, (kill_fruits, queue_piles, advance_gestures).chain())
            .add_systems(
                PostUpdate,
                (lift_rumps, release_piles, animate_piles).chain(),
            );
        app
    }

    fn step(app: &mut App, seconds: f32) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
        app.update();
    }

    fn defeated(app: &mut App, kind: FruitKind, eater: Option<Entity>) {
        let position = Transform::from_xyz(0.0, 100.0, 1.0);
        let mut fruit = Fruit {
            kind,
            hp: if eater.is_some() {
                kind.stats().hp
            } else {
                0.0
            },
            next: 1,
            progress: 200.0,
            slow: None,
            poison: None,
            pull: None,
            meal: None,
            constricted_by: None,
            nest: None,
            giraffe_pulls: Vec::new(),
        };
        if let Some(eater) = eater {
            fruit.swallow(eater, &position);
        }
        app.world_mut().spawn((fruit, position));
    }

    #[test]
    fn a_mixed_meal_drops_one_pile_and_a_click_pays_out_once() {
        let mut app = setup();
        let start = Bank::default().money;
        let monkey = app
            .world_mut()
            .spawn((
                Tower {
                    kind: AnimalKind::Monkey,
                },
                Transform::default(),
                Digestion::default(),
            ))
            .id();
        defeated(&mut app, FruitKind::Grape, None);
        defeated(&mut app, FruitKind::Grape, Some(monkey));
        app.update();
        assert_eq!(app.world().resource::<Bank>().money, start + 2);
        assert_eq!(app.world().get::<Digestion>(monkey).unwrap().food, 1);
        let world = app.world_mut();
        assert_eq!(world.query::<&Pile>().iter(world).count(), 0);

        defeated(&mut app, FruitKind::Strawberry, Some(monkey));
        app.update();
        assert_eq!(app.world().resource::<Bank>().money, start + 2);
        assert_eq!(app.world().get::<Digestion>(monkey).unwrap().food, 0);
        step(&mut app, RELEASE_TIME);
        let point = {
            let world = app.world_mut();
            assert_eq!(world.query::<&Fruit>().iter(world).count(), 0);
            let (tf, pile) = world.query::<(&Transform, &Pile)>().single(world).unwrap();
            assert_eq!(pile.fruit, FruitKind::Strawberry);
            assert_eq!(pile.value, 7);
            assert!(matches!(pile.stage, PileStage::Falling { .. }));
            tf.translation.truncate()
        };
        app.add_systems(
            Update,
            move |mut commands: Commands,
                  mut bank: ResMut<Bank>,
                  mut piles: Query<(Entity, &Transform, &mut Pile)>| {
                if claim_pile(&mut commands, &mut bank, &mut piles, point) {
                    assert!(!claim_pile(&mut commands, &mut bank, &mut piles, point));
                }
            },
        );
        step(&mut app, 0.02);
        assert_eq!(app.world().resource::<Bank>().money, start + 2);
        step(&mut app, FALL_TIME);
        step(&mut app, 0.02);
        app.update();
        assert_eq!(app.world().resource::<Bank>().money, start + 9);
        let world = app.world_mut();
        assert_eq!(world.query::<&Pile>().iter(world).count(), 0);
    }

    #[test]
    fn the_drop_starts_at_the_raised_rump_and_lands_behind_the_tower() {
        let mut app = setup();
        let owner = app
            .world_mut()
            .spawn((
                Tower {
                    kind: AnimalKind::Parrot,
                },
                Transform::default(),
                Digestion::default(),
            ))
            .id();
        let body_pose = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2));
        let body = app.world_mut().spawn(body_pose).id();
        let front = Vec3::new(0.0, -6.0, 10.0);
        let rear = Vec3::new(0.0, 0.0, -21.0);
        let rig = app
            .world_mut()
            .spawn((
                RumpRig::forward_z(owner, body, front, rear, 0.42),
                Transform::default(),
            ))
            .id();
        defeated(&mut app, FruitKind::Strawberry, Some(owner));
        step(&mut app, 0.0);
        let world = app.world_mut();
        let (pile, visibility) = world.query::<(&Pile, &Visibility)>().single(world).unwrap();
        assert!(matches!(pile.stage, PileStage::Waiting { .. }));
        assert_eq!(*visibility, Visibility::Hidden);

        step(&mut app, RELEASE_TIME);
        let world = app.world_mut();
        let rig_pose = *world.get::<Transform>(rig).unwrap();
        let planted = body_pose.transform_point(front);
        assert!(
            rig_pose
                .transform_point(planted)
                .abs_diff_eq(planted, 0.001)
        );
        let outlet = rig_pose.transform_point(body_pose.transform_point(rear));
        assert!(outlet.y > 10.0);
        let (pile, tf) = world.query::<(&Pile, &Transform)>().single(world).unwrap();
        let PileStage::Falling { start, .. } = pile.stage else {
            panic!("pile should have left the rump")
        };
        assert!(start.abs_diff_eq(outlet, 0.001));
        assert!(tf.translation.x < outlet.x - 20.0);
        assert!(world.get::<Transform>(pile.visual).unwrap().translation.y > 4.0);

        step(&mut app, FALL_TIME);
        let world = app.world_mut();
        let pile = world.query::<&Pile>().single(world).unwrap();
        assert!(matches!(pile.stage, PileStage::Landed { .. }));
        assert_eq!(
            world.get::<Transform>(pile.visual).unwrap().translation,
            Vec3::Z * 3.0
        );
    }

    #[test]
    fn a_completed_batch_still_lands_if_the_owner_is_sold() {
        let mut app = setup();
        let owner = app
            .world_mut()
            .spawn((
                Tower {
                    kind: AnimalKind::Parrot,
                },
                Transform::default(),
                Digestion::default(),
            ))
            .id();
        defeated(&mut app, FruitKind::Strawberry, Some(owner));
        step(&mut app, 0.0);
        app.world_mut().despawn(owner);
        step(&mut app, FALL_TIME);
        let world = app.world_mut();
        let pile = world.query::<&Pile>().single(world).unwrap();
        assert!(matches!(pile.stage, PileStage::Landed { .. }));
        assert_eq!(pile.value, 4);
    }

    #[test]
    fn owners_have_separate_appetites_and_unfinished_meals_do_not_count() {
        let mut app = setup();
        let bird = app
            .world_mut()
            .spawn((
                Tower {
                    kind: AnimalKind::Parrot,
                },
                Transform::from_xyz(-90.0, 0.0, 0.0),
                Digestion::default(),
            ))
            .id();
        let hippo = app
            .world_mut()
            .spawn((
                Tower {
                    kind: AnimalKind::Hippo,
                },
                Transform::from_xyz(90.0, 0.0, 0.0),
                Digestion::default(),
            ))
            .id();
        defeated(&mut app, FruitKind::Grape, Some(bird));
        defeated(&mut app, FruitKind::Grape, Some(hippo));
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&Pile>().iter(world).count(), 0);

        defeated(&mut app, FruitKind::Grape, Some(bird));
        defeated(&mut app, FruitKind::Grape, Some(hippo));
        let world = app.world_mut();
        let (mut fruit, tf) = world
            .query::<(&mut Fruit, &Transform)>()
            .iter_mut(world)
            .find(|(fruit, _)| fruit.eaten_by() == Some(hippo))
            .unwrap();
        fruit.begin_meal(hippo, tf);
        app.update();
        assert_eq!(app.world().get::<Digestion>(hippo).unwrap().food, 1);
        let world = app.world_mut();
        let pile = world.query::<&Pile>().single(world).unwrap();
        assert_eq!(pile.fruit, FruitKind::Grape);
        assert_eq!(pile.value, 6);
    }
}
