use bevy::asset::RenderAssetUsages;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::{BUTTON_BG, GOLD, PANEL_BG, UiButton, set_text, spawn_button, text};
use crate::{
    GameState, HiddenInMenu,
    economy::{Bank, LifeLost, START_LIVES},
    map::{HUD_HEIGHT, SIDEBAR_WIDTH},
    wave::{Waves, wave_bonus},
};

const HEART_COUNT: usize = (START_LIVES / 2) as usize;
const HEART_SIZE: u32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeartState {
    Full,
    Half,
    Empty,
}

/// Splits lives into hearts (2 lives = 1 heart).
pub fn heart_states(lives: u32) -> Vec<HeartState> {
    (0..HEART_COUNT as u32)
        .map(|i| match lives.saturating_sub(i * 2) {
            0 => HeartState::Empty,
            1 => HeartState::Half,
            _ => HeartState::Full,
        })
        .collect()
}

#[derive(Resource)]
struct HeartImages {
    full: Handle<Image>,
    half: Handle<Image>,
    empty: Handle<Image>,
}

#[derive(Component)]
struct Heart(usize);

#[derive(Component)]
struct HeartRow;

#[derive(Component)]
struct MoneyText;

#[derive(Component)]
struct WaveText;

#[derive(Component)]
struct WaveButton;

/// Shakes the hearts after taking damage.
#[derive(Resource, Default)]
struct HeartShake(Option<Timer>);

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HeartShake>()
            .add_systems(Startup, (create_heart_images, setup_hud).chain())
            .add_systems(Update, (update_hud, shake_hearts));
    }
}

fn create_heart_images(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let red = [220, 40, 50, 255];
    let grey = [70, 60, 60, 255];
    let mut make = |fill_until: u32| images.add(heart_image(red, grey, fill_until));
    let images = HeartImages {
        full: make(HEART_SIZE),
        half: make(HEART_SIZE / 2),
        empty: make(0),
    };
    commands.insert_resource(images);
}

/// Draws a heart. Pixels left of `fill_until` are red, the rest grey.
fn heart_image(fill: [u8; 4], empty: [u8; 4], fill_until: u32) -> Image {
    let outline = [25, 10, 10, 255];
    let mut data = Vec::with_capacity((HEART_SIZE * HEART_SIZE * 4) as usize);
    let inside = |x: f32, y: f32, scale: f32| {
        let (x, y) = (x / scale, y / scale);
        (x * x + y * y - 1.0).powi(3) - x * x * y * y * y <= 0.0
    };
    for py in 0..HEART_SIZE {
        for px in 0..HEART_SIZE {
            // Map the pixel into heart coordinates (y up).
            let x = (px as f32 + 0.5) / HEART_SIZE as f32 * 2.6 - 1.3;
            let y = 1.3 - (py as f32 + 0.5) / HEART_SIZE as f32 * 2.6;
            let pixel = if inside(x, y, 1.0) {
                if px < fill_until { fill } else { empty }
            } else if inside(x, y, 1.15) {
                outline
            } else {
                [0, 0, 0, 0]
            };
            data.extend_from_slice(&pixel);
        }
    }
    Image::new(
        Extent3d {
            width: HEART_SIZE,
            height: HEART_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn setup_hud(mut commands: Commands, hearts: Res<HeartImages>) {
    let bar = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                left: px(0),
                right: px(SIDEBAR_WIDTH),
                height: px(HUD_HEIGHT),
                padding: UiRect::horizontal(px(12)),
                column_gap: px(24),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(PANEL_BG),
            HiddenInMenu,
        ))
        .id();

    let row = commands
        .spawn((
            HeartRow,
            Node {
                column_gap: px(2),
                ..default()
            },
            ChildOf(bar),
        ))
        .id();
    for i in 0..HEART_COUNT {
        commands.spawn((
            Heart(i),
            ImageNode::new(hearts.full.clone()),
            Node {
                width: px(26),
                height: px(26),
                ..default()
            },
            ChildOf(row),
        ));
    }

    commands.spawn((MoneyText, text("", 22.0), TextColor(GOLD), ChildOf(bar)));
    commands.spawn((WaveText, text("", 20.0), ChildOf(bar)));
    // Spacer pushes the wave button to the right.
    commands.spawn((
        Node {
            flex_grow: 1.0,
            ..default()
        },
        ChildOf(bar),
    ));
    spawn_button(&mut commands, bar, (WaveButton, text("", 18.0)), BUTTON_BG).observe(
        |click: On<PointerClick>, mut waves: ResMut<Waves>, state: Res<State<GameState>>| {
            if click.button == PointerButton::Primary && *state.get() == GameState::Playing {
                waves.start_next();
            }
        },
    );
}

fn update_hud(
    bank: Res<Bank>,
    waves: Res<Waves>,
    images: Res<HeartImages>,
    mut hearts: Query<(&Heart, &mut ImageNode)>,
    mut money: Single<&mut Text, (With<MoneyText>, Without<WaveText>, Without<WaveButton>)>,
    mut wave: Single<&mut Text, (With<WaveText>, Without<MoneyText>, Without<WaveButton>)>,
    mut wave_btn: Single<
        (&mut Text, &ChildOf),
        (With<WaveButton>, Without<MoneyText>, Without<WaveText>),
    >,
    mut buttons: Query<&mut UiButton>,
) {
    let states = heart_states(bank.lives);
    for (heart, mut img) in &mut hearts {
        let handle = match states[heart.0] {
            HeartState::Full => &images.full,
            HeartState::Half => &images.half,
            HeartState::Empty => &images.empty,
        };
        if img.image != *handle {
            img.image = handle.clone();
        }
    }
    set_text(&mut money, format!("{}$", bank.money));
    set_text(&mut wave, format!("Welle {}", waves.number));

    let (btn_text, parent) = &mut *wave_btn;
    let label = if waves.running {
        format!("Welle {} läuft …", waves.number)
    } else {
        format!(
            "Welle {} starten [Leertaste] (+{}$ Bonus)",
            waves.number + 1,
            wave_bonus(waves.number + 1)
        )
    };
    set_text(btn_text, label);
    if let Ok(mut b) = buttons.get_mut(parent.parent()) {
        b.enabled = !waves.running;
    }
}

fn shake_hearts(
    time: Res<Time>,
    mut shake: ResMut<HeartShake>,
    mut lost: MessageReader<LifeLost>,
    mut row: Single<&mut Node, With<HeartRow>>,
    mut hearts: Query<&mut ImageNode, With<Heart>>,
) {
    if lost.read().count() > 0 {
        shake.0 = Some(Timer::from_seconds(0.4, TimerMode::Once));
    }
    let Some(timer) = &mut shake.0 else {
        return;
    };
    timer.tick(time.delta());
    let done = timer.is_finished();
    let offset = if done {
        0.0
    } else {
        (timer.elapsed_secs() * 60.0).sin() * 5.0
    };
    row.left = px(offset);
    let tint = if done {
        Color::WHITE
    } else {
        Color::srgb(1.0, 0.5, 0.5)
    };
    for mut img in &mut hearts {
        img.color = tint;
    }
    if done {
        shake.0 = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use HeartState::*;

    #[test]
    fn full_lives_are_full_hearts() {
        assert!(heart_states(START_LIVES).iter().all(|h| *h == Full));
    }

    #[test]
    fn odd_lives_show_half_heart() {
        let h = heart_states(5);
        assert_eq!(&h[..4], &[Full, Full, Half, Empty]);
    }

    #[test]
    fn no_lives_all_empty() {
        assert!(heart_states(0).iter().all(|h| *h == Empty));
    }
}
