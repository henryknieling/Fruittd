use bevy::picking::events::{PointerClick, PointerOut, PointerOver};
use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx};

use super::{GOLD, PANEL_BG, UiButton, text};
use crate::{
    HiddenInMenu,
    config::AnimalKind,
    economy::Bank,
    map::{SHOP_HEIGHT, SIDEBAR_WIDTH},
    tower::{AnimalSprites, Placing, SelectedTower},
};

const CARD_BG: Color = Color::srgb(0.3, 0.25, 0.2);

#[derive(Component)]
struct ShopCard(AnimalKind);

/// Animal currently hovered in the shop (shown in the sidebar).
#[derive(Resource, Default)]
pub struct HoveredShop(pub Option<AnimalKind>);

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HoveredShop>()
            .add_systems(Startup, setup_shop)
            .add_systems(Update, update_cards);
    }
}

fn setup_shop(mut commands: Commands, sprites: Res<AnimalSprites>) {
    let bar = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                left: px(0),
                right: px(SIDEBAR_WIDTH),
                height: px(SHOP_HEIGHT),
                padding: UiRect::all(px(8)),
                column_gap: px(8),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(PANEL_BG),
            HiddenInMenu,
        ))
        .id();

    for (i, kind) in AnimalKind::ALL.into_iter().enumerate() {
        let info = kind.info();
        let card = commands
            .spawn((
                ShopCard(kind),
                UiButton::new(CARD_BG),
                Node {
                    width: px(120),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(3)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(CARD_BG),
                BorderColor::all(Color::NONE),
                ChildOf(bar),
            ))
            .observe(
                move |click: On<PointerClick>,
                      mut placing: ResMut<Placing>,
                      mut selected: ResMut<SelectedTower>,
                      mut sfx: MessageWriter<PlaySfx>| {
                    if click.button == PointerButton::Primary {
                        placing.0 = Some(kind);
                        selected.0 = None;
                        sfx.write(PlaySfx(Sfx::Select));
                    }
                },
            )
            .observe(
                move |over: On<PointerOver>,
                      mut hovered: ResMut<HoveredShop>,
                      mut q: Query<&mut UiButton>| {
                    hovered.0 = Some(kind);
                    if let Ok(mut b) = q.get_mut(over.entity) {
                        b.hovered = true;
                    }
                },
            )
            .observe(
                |out: On<PointerOut>,
                 mut hovered: ResMut<HoveredShop>,
                 mut q: Query<&mut UiButton>| {
                    hovered.0 = None;
                    if let Ok(mut b) = q.get_mut(out.entity) {
                        b.hovered = false;
                    }
                },
            )
            .id();

        commands.spawn((
            ImageNode::new(sprites.get(kind)),
            Node {
                width: px(48),
                height: px(48),
                ..default()
            },
            ChildOf(card),
        ));
        commands.spawn((text(info.name, 16.0), ChildOf(card)));
        commands.spawn((
            text(format!("[{}]  {}$", i + 1, info.cost), 14.0),
            TextColor(GOLD),
            ChildOf(card),
        ));
    }
}

fn update_cards(
    bank: Res<Bank>,
    placing: Res<Placing>,
    mut cards: Query<(&ShopCard, &mut UiButton, &mut BorderColor)>,
) {
    for (card, mut button, mut border) in &mut cards {
        let affordable = bank.money >= card.0.info().cost;
        if button.enabled != affordable {
            button.enabled = affordable;
        }
        let color = if placing.0 == Some(card.0) {
            GOLD
        } else {
            Color::NONE
        };
        if border.top != color {
            *border = BorderColor::all(color);
        }
    }
}
