mod piles;

use bevy::prelude::*;

use crate::{GameEntity, GameState, config::FruitKind, projectile::kill_fruits};

pub(crate) use piles::{Digestion, Pile, RumpRig, claim_pile};

pub const START_MONEY: u32 = 200;
/// Lives = half hearts. 20 lives = 10 hearts.
pub const START_LIVES: u32 = 20;

#[derive(Resource)]
pub struct Bank {
    pub money: u32,
    pub lives: u32,
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            money: START_MONEY,
            lives: START_LIVES,
        }
    }
}

impl Bank {
    pub fn take_damage(&mut self, amount: u32) {
        self.lives = self.lives.saturating_sub(amount);
    }
}

/// A fruit reached the end of the path.
#[derive(Message)]
pub struct LifeLost {
    pub amount: u32,
    pub pos: Vec2,
}

#[derive(Message)]
pub(crate) struct MealFinished {
    pub owner: Entity,
    pub kind: FruitKind,
}

/// Rising damage or reward number in the game world.
#[derive(Component)]
pub(crate) struct FloatingText(pub Timer);

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bank>()
            .add_message::<LifeLost>()
            .add_message::<MealFinished>()
            .add_systems(PreStartup, piles::prepare_assets)
            .add_systems(OnEnter(GameState::Playing), |mut bank: ResMut<Bank>| {
                *bank = Bank::default();
            })
            .add_systems(
                Update,
                (lose_lives, check_game_over)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                (piles::queue_piles, piles::advance_gestures)
                    .chain()
                    .after(kill_fruits)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                PostUpdate,
                (
                    piles::lift_rumps,
                    piles::release_piles,
                    piles::animate_piles,
                )
                    .chain()
                    .before(TransformSystems::Propagate)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(Update, animate_floating_text);
    }
}

fn lose_lives(
    mut commands: Commands,
    mut bank: ResMut<Bank>,
    mut messages: MessageReader<LifeLost>,
) {
    for msg in messages.read() {
        bank.take_damage(msg.amount);
        commands.spawn((
            GameEntity,
            FloatingText(Timer::from_seconds(1.0, TimerMode::Once)),
            Text2d::new(format!("-{}", msg.amount)),
            TextFont::from_font_size(28.0),
            TextColor(Color::srgb(1.0, 0.2, 0.2)),
            Transform::from_translation((msg.pos + Vec2::new(-60.0, 0.0)).extend(10.0)),
        ));
    }
}

fn animate_floating_text(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut FloatingText, &mut Transform, &mut TextColor)>,
) {
    for (e, mut ft, mut tf, mut color) in &mut q {
        ft.0.tick(time.delta());
        tf.translation.y += 40.0 * time.delta_secs();
        color.0.set_alpha(1.0 - ft.0.fraction());
        if ft.0.is_finished() {
            commands.entity(e).despawn();
        }
    }
}

fn check_game_over(bank: Res<Bank>, mut next: ResMut<NextState<GameState>>) {
    if bank.lives == 0 {
        next.set(GameState::GameOver);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::FruitKind;

    #[test]
    fn fruit_damage_is_subtracted() {
        let mut bank = Bank::default();
        bank.take_damage(FruitKind::Pineapple.stats().damage);
        assert_eq!(bank.lives, START_LIVES - 6);
    }

    #[test]
    fn lives_never_go_negative() {
        let mut bank = Bank::default();
        bank.take_damage(1000);
        assert_eq!(bank.lives, 0);
    }
}
