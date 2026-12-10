mod hud;
mod menu;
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
            .add_systems(Update, style_buttons)
            .add_systems(PostUpdate, apply_font)
            .add_plugins((
                hud::HudPlugin,
                shop::ShopPlugin,
                sidebar::SidebarPlugin,
                menu::MenuPlugin,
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

fn style_buttons(mut q: Query<(&UiButton, &mut BackgroundColor)>) {
    for (button, mut bg) in &mut q {
        let color = match (button.enabled, button.hovered) {
            (false, _) => DISABLED_BG,
            (true, true) => button.base.lighter(0.08),
            (true, false) => button.base,
        };
        if bg.0 != color {
            bg.0 = color;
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
    button
        .with_child(label)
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
    button
}

/// Only sets the text if it changed (avoids needless relayout).
pub fn set_text(text: &mut Text, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}
