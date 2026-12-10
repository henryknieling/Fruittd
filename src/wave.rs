use bevy::prelude::*;

use crate::{
    GameState,
    config::{FruitKind, TowerStats},
    economy::Bank,
    enemy::{Fruit, spawn_fruit},
    map::Path,
    tower::Tower,
};

#[derive(Resource)]
pub struct Waves {
    /// Number of the current or last played wave.
    pub number: u32,
    /// Is a wave running? Otherwise it is a build break.
    pub running: bool,
    queue: Vec<FruitKind>,
    spawn_timer: Timer,
}

impl Default for Waves {
    fn default() -> Self {
        Self {
            number: 0,
            running: false,
            queue: Vec::new(),
            spawn_timer: Timer::from_seconds(0.6, TimerMode::Repeating),
        }
    }
}

impl Waves {
    pub fn start_next(&mut self) {
        if self.running {
            return;
        }
        self.number += 1;
        self.queue = wave_composition(self.number);
        self.running = true;
    }
}

/// Bonus for surviving a wave.
pub fn wave_bonus(n: u32) -> u32 {
    50 + n * 10
}

/// Wave composition: every wave adds larger fruits.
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
    q.reverse(); // pop() takes from the back, so small fruits come first
    q
}

pub struct WavePlugin;

impl Plugin for WavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Waves>()
            .add_systems(OnEnter(GameState::Playing), |mut waves: ResMut<Waves>| {
                *waves = Waves::default();
            })
            .add_systems(
                Update,
                (start_with_key, run_waves).run_if(in_state(GameState::Playing)),
            );
    }
}

fn start_with_key(keys: Res<ButtonInput<KeyCode>>, mut waves: ResMut<Waves>) {
    if keys.just_pressed(KeyCode::Space) {
        waves.start_next();
    }
}

fn run_waves(
    mut commands: Commands,
    time: Res<Time>,
    path: Res<Path>,
    mut waves: ResMut<Waves>,
    mut bank: ResMut<Bank>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    fruits: Query<(), With<Fruit>>,
    towers: Query<&TowerStats, With<Tower>>,
) {
    if !waves.running {
        return;
    }
    if waves.queue.is_empty() {
        if fruits.is_empty() {
            // Wave cleared: pay out the bonus and animal income.
            waves.running = false;
            let income: u32 = towers.iter().map(|s| s.income).sum();
            bank.money += wave_bonus(waves.number) + income;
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

    #[test]
    fn next_wave_only_starts_during_break() {
        let mut waves = Waves::default();
        waves.start_next();
        waves.start_next();
        assert_eq!(waves.number, 1);
        assert!(waves.running);
    }
}
