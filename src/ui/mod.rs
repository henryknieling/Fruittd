pub mod animal_detail;
mod animals_panel;
pub mod fade;
mod hud;
pub mod menu;
mod pause;
pub mod settings_panel;
mod shop;
mod sidebar;

use bevy::color::Luminance;
use bevy::picking::events::{PointerOut, PointerOver};
use bevy::prelude::*;

pub const PANEL_BG: Color = Color::srgba(0.12, 0.1, 0.08, 0.92);
pub const BUTTON_BG: Color = Color::srgb(0.25, 0.5, 0.25);
pub const DISABLED_BG: Color = Color::srgb(0.3, 0.3, 0.3);
pub const GOLD: Color = Color::srgb(1.0, 0.85, 0.3);

#[derive(Resource)]
pub struct UiFont(pub Handle<Font>);

/// Button with hover effect. `enabled = false` greys it out.
#[derive(Component)]
pub struct UiButton {
    pub enabled: bool,
    pub base: Color,
    hovered: bool,
}

impl UiButton {
    pub fn is_hovered(&self) -> bool {
        self.hovered
    }

    pub fn new(base: Color) -> Self {
        Self {
            enabled: true,
            base,
            hovered: false,
        }
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, load_font)
            .add_systems(Update, (style_buttons, animate_ui))
            .add_systems(PostUpdate, apply_font)
            .add_plugins((
                hud::HudPlugin,
                shop::ShopPlugin,
                sidebar::SidebarPlugin,
                menu::MenuPlugin,
                pause::PausePlugin,
                settings_panel::SettingsPanelPlugin,
                fade::FadePlugin,
                animals_panel::AnimalsPanelPlugin,
                animal_detail::AnimalDetailPlugin,
            ));
    }
}

fn load_font(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(UiFont(assets.load("fonts/FiraSans-Bold.ttf")));
}

/// Applies the game font to every new text.
fn apply_font(font: Res<UiFont>, mut texts: Query<&mut TextFont, Added<TextFont>>) {
    for mut text_font in &mut texts {
        *text_font = text_font.clone().with_font(font.0.clone());
    }
}

/// Menu buttons whose bottom edge follows the button color.
#[derive(Component)]
struct Chunky;

fn style_buttons(
    mut q: Query<(
        &UiButton,
        &mut BackgroundColor,
        Option<&mut BorderColor>,
        Has<Chunky>,
    )>,
) {
    for (button, mut bg, border, chunky) in &mut q {
        let color = match (button.enabled, button.hovered) {
            (false, _) => DISABLED_BG,
            (true, true) => button.base.lighter(0.08),
            (true, false) => button.base,
        };
        if bg.0 != color {
            bg.0 = color;
        }
        if chunky && let Some(mut border) = border {
            let edge = color.darker(0.15);
            if border.bottom != edge {
                border.bottom = edge;
            }
        }
    }
}

/// White text (default color). Add a `TextColor` alongside for other colors.
pub fn text(value: impl Into<String>, size: f32) -> impl Bundle {
    (Text::new(value), TextFont::from_font_size(size))
}

/// Spawns a labeled button as a child of `parent`.
pub fn spawn_button<'a>(
    commands: &'a mut Commands,
    parent: Entity,
    label: impl Bundle,
    base: Color,
) -> EntityCommands<'a> {
    let mut button = commands.spawn((
        UiButton::new(base),
        Node {
            padding: UiRect::axes(px(14), px(8)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(base),
        ChildOf(parent),
    ));
    button.with_child(label);
    make_hoverable(&mut button);
    button
}

/// Tracks the hover state for a `UiButton`.
pub fn make_hoverable(button: &mut EntityCommands) {
    button
        .observe(|over: On<PointerOver>, mut q: Query<&mut UiButton>| {
            if let Ok(mut b) = q.get_mut(over.entity) {
                b.hovered = true;
            }
        })
        .observe(|out: On<PointerOut>, mut q: Query<&mut UiButton>| {
            if let Ok(mut b) = q.get_mut(out.entity) {
                b.hovered = false;
            }
        });
}

pub const MENU_GREEN: Color = Color::srgb(0.36, 0.68, 0.27);
pub const MENU_WOOD: Color = Color::srgb(0.6, 0.4, 0.22);
pub const MENU_RED: Color = Color::srgb(0.78, 0.33, 0.27);
pub const MENU_PANEL: Color = Color::srgb(0.16, 0.12, 0.08);
pub const MENU_BORDER: Color = Color::srgb(0.5, 0.34, 0.18);
pub const TEXT_SHADOW: TextShadow = TextShadow {
    offset: Vec2::new(0.0, 3.0),
    color: Color::srgba(0.0, 0.0, 0.0, 0.45),
};

/// Pop-in, hover zoom and floating for UI nodes.
#[derive(Component, Default)]
pub struct UiAnim {
    /// Seconds before the node pops in.
    pub delay: f32,
    /// Floating amplitude in px.
    pub bob: f32,
    age: f32,
    hover: f32,
}

impl UiAnim {
    pub fn pop(delay: f32) -> Self {
        Self { delay, ..default() }
    }
}

fn animate_ui(
    time: Res<Time<Real>>,
    mut q: Query<(&mut UiAnim, &mut UiTransform, Option<&UiButton>)>,
) {
    let dt = time.delta_secs();
    for (mut anim, mut tf, button) in &mut q {
        anim.age += dt;
        let hovered = button.is_some_and(|b| b.enabled && b.hovered);
        let target = if hovered { 1.0 } else { 0.0 };
        anim.hover += (target - anim.hover) * (dt * 14.0).min(1.0);
        // Ease-out-back from 0.6 to 1.0.
        let t = ((anim.age - anim.delay) / 0.45).clamp(0.0, 1.0);
        let c = 1.7;
        let back = 1.0 + (c + 1.0) * (t - 1.0).powi(3) + c * (t - 1.0).powi(2);
        let pop = if t <= 0.0 { 0.0 } else { 0.6 + 0.4 * back };
        let y = (anim.age * 1.6).sin() * anim.bob;
        let new = UiTransform {
            scale: Vec2::splat(pop * (1.0 + 0.05 * anim.hover)),
            translation: Val2::px(0.0, y),
            ..default()
        };
        tf.set_if_neq(new);
    }
}

/// Big, chunky menu button with a 3D edge.
pub fn menu_button<'a>(
    commands: &'a mut Commands,
    parent: Entity,
    label: impl Bundle,
    base: Color,
    width: f32,
    height: f32,
) -> EntityCommands<'a> {
    let mut button = spawn_button(commands, parent, label, base);
    button.insert((
        Node {
            width: px(width),
            height: px(height),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::bottom(px(5)),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        BorderColor::all(base.darker(0.15)),
        Chunky,
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.3), px(0), px(4), px(0), px(8)),
        UiTransform::default(),
    ));
    button
}

/// Centered, dimmed full-screen layer with a panel. Returns the panel.
pub fn spawn_modal(commands: &mut Commands, root: impl Bundle, width: f32) -> Entity {
    let backdrop = commands
        .spawn((
            root,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
        ))
        .id();
    commands
        .spawn((
            Node {
                width: px(width),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(px(28)),
                row_gap: px(14),
                border: UiRect::all(px(4)),
                border_radius: BorderRadius::all(px(18)),
                ..default()
            },
            BackgroundColor(MENU_PANEL),
            BorderColor::all(MENU_BORDER),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.5),
                px(0),
                px(8),
                px(0),
                px(24),
            ),
            UiTransform::default(),
            UiAnim::pop(0.0),
            ChildOf(backdrop),
        ))
        .id()
}

/// Only sets the text if it changed (avoids needless relayout).
pub fn set_text(text: &mut Text, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}
