use bevy::prelude::*;

use crate::{
    GameState,
    config::FruitKind,
    enemy::{Fruit, spawn_fruit},
    map::Path,
};

#[derive(Resource)]
pub struct Waves {
    pub number: u32,
    queue: Vec<FruitKind>,
    spawn_timer: Timer,
    pause: Timer,
}

impl Default for Waves {
    fn default() -> Self {
        Self {
            number: 0,
            queue: Vec::new(),
            spawn_timer: Timer::from_seconds(0.6, TimerMode::Repeating),
            pause: Timer::from_seconds(3.0, TimerMode::Once),
        }
    }
}

/// Zusammensetzung einer Welle: mit jeder Welle kommen größere Früchte dazu.
fn wave_composition(n: u32) -> Vec<FruitKind> {
    use FruitKind::*;
    let mut q = Vec::new();
    q.extend(std::iter::repeat_n(Grape, (5 + n * 2) as usize));
    if n >= 2 {
        q.extend(std::iter::repeat_n(Strawberry, (n * 2) as usize));
    }
    if n >= 4 {
        q.extend(std::iter::repeat_n(Banana, (n - 2) as usize));
    }
    if n >= 6 {
        q.extend(std::iter::repeat_n(Apple, (n - 4) as usize));
    }
    if n >= 8 {
        q.extend(std::iter::repeat_n(Pineapple, (n - 6) as usize));
    }
    if n.is_multiple_of(10) {
        q.extend(std::iter::repeat_n(Watermelon, (n / 10) as usize));
    }
    q.reverse(); // pop() von hinten → kleine Früchte zuerst
    q
}

pub struct WavePlugin;

impl Plugin for WavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Waves>()
            .add_systems(Update, run_waves.run_if(in_state(GameState::Playing)));
    }
}

fn run_waves(
    mut commands: Commands,
    time: Res<Time>,
    path: Res<Path>,
    mut waves: ResMut<Waves>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    fruits: Query<(), With<Fruit>>,
) {
    if waves.queue.is_empty() {
        if !fruits.is_empty() {
            return;
        }
        if waves.pause.tick(time.delta()).is_finished() {
            waves.number += 1;
            waves.queue = wave_composition(waves.number);
            waves.pause.reset();
        }
        return;
    }
    if waves.spawn_timer.tick(time.delta()).just_finished()
        && let Some(kind) = waves.queue.pop()
    {
        spawn_fruit(
            &mut commands,
            &mut meshes,
            &mut materials,
            kind,
            path.0[0],
            1,
            0.0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_wave_only_grapes() {
        assert!(wave_composition(1).iter().all(|k| *k == FruitKind::Grape));
    }

    #[test]
    fn watermelon_every_tenth_wave() {
        assert!(wave_composition(10).contains(&FruitKind::Watermelon));
        assert!(!wave_composition(9).contains(&FruitKind::Watermelon));
    }

    #[test]
    fn small_fruits_spawn_first() {
        let q = wave_composition(10);
        assert_eq!(q.last(), Some(&FruitKind::Grape));
    }
}
