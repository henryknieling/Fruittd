//! Fades the screen to black and back when switching between game states.

use bevy::prelude::*;

use crate::GameState;

const FADE_SECS: f32 = 0.25;

#[derive(Resource, Default)]
pub struct Transition {
    target: Option<GameState>,
    /// 0 = transparent, 1 = black.
    alpha: f32,
}

impl Transition {
    /// Fades out, switches to `state` and fades back in.
    pub fn go(&mut self, state: GameState) {
        if self.target.is_none() {
            self.target = Some(state);
        }
    }
}

#[derive(Component)]
struct FadeOverlay;

pub struct FadePlugin;

impl Plugin for FadePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Transition {
            target: None,
            alpha: 1.0,
        })
        .add_systems(Startup, spawn_overlay)
        .add_systems(Update, fade);
    }
}

fn spawn_overlay(mut commands: Commands) {
    commands.spawn((
        FadeOverlay,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        GlobalZIndex(1000),
    ));
}

fn fade(
    time: Res<Time<Real>>,
    mut transition: ResMut<Transition>,
    mut next: ResMut<NextState<GameState>>,
    overlay: Single<(&mut BackgroundColor, &mut Visibility), With<FadeOverlay>>,
) {
    let step = time.delta_secs() / FADE_SECS;
    let (mut bg, mut vis) = overlay.into_inner();
    if let Some(target) = transition.target {
        transition.alpha = (transition.alpha + step).min(1.0);
        if transition.alpha >= 1.0 {
            next.set(target);
            transition.target = None;
        }
    } else if transition.alpha > 0.0 {
        transition.alpha = (transition.alpha - step).max(0.0);
    } else {
        // Hidden overlays don't block clicks.
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    vis.set_if_neq(Visibility::Inherited);
    // Smoothstep for a softer fade.
    let a = transition.alpha;
    bg.0 = Color::BLACK.with_alpha(a * a * (3.0 - 2.0 * a));
}
