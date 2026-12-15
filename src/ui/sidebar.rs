use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use super::{GOLD, PANEL_BG, set_text, shop::HoveredShop, spawn_button, text};
use crate::{
    HiddenInMenu,
    audio::{PlaySfx, Sfx},
    config::{AnimalKind, TowerStats},
    economy::{Bank, Digestion},
    elephant::{TRUNK_RANGE, TUSK_DAMAGE, TUSK_RANGE},
    giraffe::{SWING_RANGE, TONGUE_DAMAGE, swing_cooldown},
    hippo::{BIG_BITE_MULTIPLIER, BIG_BITE_RADIUS},
    map::SIDEBAR_WIDTH,
    monkey::TAIL_RANGE,
    parrot::SWIPE_RADIUS,
    snake::{GRIP_COOLDOWN, GRIP_RANGE},
    tower::{AnimalSprites, Placing, SelectedTower, Tower, sell_tower, sell_value},
};

const SELL_BG: Color = Color::srgb(0.6, 0.25, 0.2);
/// All sidebar texts, so a single system can fill them.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum SidebarText {
    Title,
    Desc,
    Stats,
    Help,
    Sell,
}

/// Sections that are shown or hidden depending on the selection.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Section {
    Animal,
    Sell,
    Help,
}

#[derive(Component)]
struct SidebarImage;

pub struct SidebarPlugin;

impl Plugin for SidebarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_sidebar)
            .add_systems(Update, update_sidebar);
    }
}

fn setup_sidebar(mut commands: Commands) {
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                right: px(0),
                bottom: px(0),
                width: px(SIDEBAR_WIDTH),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12)),
                row_gap: px(8),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            HiddenInMenu,
        ))
        .id();

    // Help, shown when nothing is selected.
    let help = commands
        .spawn((
            Section::Help,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    commands.spawn((text("Fruittd", 28.0), TextColor(GOLD), ChildOf(help)));
    commands.spawn((SidebarText::Help, text("", 15.0), ChildOf(help)));

    // Animal info (shop preview or selected tower).
    let animal = commands
        .spawn((
            Section::Animal,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    let header = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            },
            ChildOf(animal),
        ))
        .id();
    commands.spawn((
        SidebarImage,
        ImageNode::default(),
        Node {
            width: px(64),
            height: px(64),
            ..default()
        },
        ChildOf(header),
    ));
    commands.spawn((SidebarText::Title, text("", 26.0), ChildOf(header)));
    commands.spawn((
        SidebarText::Desc,
        text("", 14.0),
        TextColor(Color::srgb(0.8, 0.8, 0.75)),
        ChildOf(animal),
    ));
    commands.spawn((SidebarText::Stats, text("", 15.0), ChildOf(animal)));

    // Selling is available for placed towers.
    let sell_section = commands
        .spawn((
            Section::Sell,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    let sell = spawn_button(
        &mut commands,
        sell_section,
        (SidebarText::Sell, text("", 16.0)),
        SELL_BG,
    )
    .observe(
        |click: On<PointerClick>,
         mut commands: Commands,
         mut selected: ResMut<SelectedTower>,
         mut bank: ResMut<Bank>,
         towers: Query<&Tower>,
         mut sfx: MessageWriter<PlaySfx>| {
            if click.button != PointerButton::Primary {
                return;
            }
            if let Some(e) = selected.0
                && let Ok(tower) = towers.get(e)
            {
                sell_tower(&mut commands, e, tower, &mut bank);
                selected.0 = None;
                sfx.write(PlaySfx(Sfx::Sell));
            }
        },
    )
    .id();
    commands.entity(sell).entry::<Node>().and_modify(|mut n| {
        n.margin = UiRect::top(px(10));
    });
}

fn fmt_num(v: f32) -> String {
    let s = if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    };
    s.replace('.', ",")
}

fn stats_text(kind: AnimalKind, s: &TowerStats) -> String {
    if kind == AnimalKind::Giraffe {
        return format!(
            "Halsschwung · {} Schaden\nRadius {} · alle {} s\nZunge · {} Schaden\nRadius {} · alle {} s",
            fmt_num(s.damage),
            fmt_num(SWING_RANGE),
            fmt_num(swing_cooldown(s)),
            fmt_num(TONGUE_DAMAGE),
            fmt_num(s.range),
            fmt_num(s.cooldown),
        );
    }
    if kind == AnimalKind::Hippo {
        return format!(
            "Biss 1 und 2 · je {} Schaden\nGroßer Biss · {} Flächenschaden\nFlächenradius {}\nReichweite {} · Kombo alle {} s",
            fmt_num(s.damage),
            fmt_num(s.damage * BIG_BITE_MULTIPLIER),
            fmt_num(BIG_BITE_RADIUS),
            fmt_num(s.range),
            fmt_num(s.cooldown),
        );
    }
    if kind == AnimalKind::Elephant {
        return format!(
            "Stampfer · {} Flächenschaden\nRadius {} · alle {} s\nStoßzähne · {} Schaden\nReichweite {}\nRüssel · Reichweite {}\nGrößere Früchte dauern länger",
            fmt_num(s.damage),
            fmt_num(s.splash),
            fmt_num(s.cooldown),
            fmt_num(TUSK_DAMAGE),
            fmt_num(TUSK_RANGE),
            fmt_num(TRUNK_RANGE),
        );
    }
    if kind == AnimalKind::Parrot {
        return format!(
            "Flügelschlag · {} Flächenschaden\nSchlagradius {} · Revier {}\nNest · 1 Traube oder Erdbeere\nFrisst, sobald das Revier frei ist",
            fmt_num(s.damage),
            fmt_num(SWIPE_RADIUS),
            fmt_num(s.range),
        );
    }
    let mut lines = vec![
        format!("Schaden: {}", fmt_num(s.damage)),
        format!("Reichweite: {}", fmt_num(s.range)),
        format!("Angriffe/s: {}", fmt_num(1.0 / s.cooldown)),
    ];
    if kind == AnimalKind::Monkey {
        lines.push(format!("Schwanzgriff · Reichweite {}", fmt_num(TAIL_RANGE)));
    }
    if kind == AnimalKind::Snake {
        lines.push(format!(
            "Würgegriff · Reichweite {}\n{} s Erholung nach dem Griff",
            fmt_num(GRIP_RANGE),
            fmt_num(GRIP_COOLDOWN)
        ));
    }
    if s.multishot > 1 {
        lines.push(format!("Geschosse: {}", s.multishot));
    }
    if s.pierce > 1 {
        lines.push(format!("Durchschlag: {} Früchte", s.pierce));
    }
    if s.splash > 0.0 {
        lines.push(format!("Flächenradius: {}", fmt_num(s.splash)));
    }
    if let Some((f, t)) = s.slow {
        lines.push(format!(
            "Verlangsamt: {} % für {} s",
            fmt_num((1.0 - f) * 100.0),
            fmt_num(t)
        ));
    }
    if let Some((dps, t)) = s.poison {
        lines.push(format!("Gift: {}/s für {} s", fmt_num(dps), fmt_num(t)));
    }
    if s.big_bonus > 0.0 {
        lines.push(format!(
            "Bonus gegen große Früchte: +{} %",
            fmt_num(s.big_bonus * 100.0)
        ));
    }
    if s.income > 0 {
        lines.push(format!("Einkommen: +{}$ pro Welle", s.income));
    }
    lines.join("\n")
}

const HELP: &str = "Wähle unten ein Tier aus und setze es per Klick neben den Weg.\n\n\
Klicke ein platziertes Tier an, um seine Werte zu sehen oder es zu verkaufen.\n\n\
Klicke auf einen Haufen, um sein Geld einzusammeln.\n\n\
Starte die nächste Welle oben rechts oder mit der Leertaste.\n\n\
Esc / Rechtsklick: Auswahl abbrechen";

fn update_sidebar(
    selected: Res<SelectedTower>,
    placing: Res<Placing>,
    hovered: Res<HoveredShop>,
    sprites: Res<AnimalSprites>,
    towers: Query<(&Tower, &TowerStats, Option<&Digestion>)>,
    mut texts: Query<(&SidebarText, &mut Text)>,
    mut sections: Query<(&Section, &mut Node)>,
    mut image: Single<&mut ImageNode, With<SidebarImage>>,
) {
    let tower = selected.0.and_then(|e| towers.get(e).ok());
    let kind: Option<AnimalKind> = tower.map(|(t, _, _)| t.kind).or(hovered.0).or(placing.0);

    for (section, mut node) in &mut sections {
        let visible = match section {
            Section::Animal => kind.is_some(),
            Section::Sell => tower.is_some(),
            Section::Help => kind.is_none(),
        };
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }

    let Some(kind) = kind else {
        for (t, mut text) in &mut texts {
            if *t == SidebarText::Help {
                set_text(&mut text, HELP.into());
            }
        }
        return;
    };
    let info = kind.info();
    let handle = sprites.get(kind);
    if image.image != handle {
        image.image = handle;
    }

    for (t, mut text) in &mut texts {
        let value = match (*t, tower) {
            (SidebarText::Title, _) => info.name.to_string(),
            (SidebarText::Desc, Some(_)) => info.desc.to_string(),
            (SidebarText::Desc, None) => format!("{}\nKosten: {}$", info.desc, info.cost),
            (SidebarText::Stats, Some((_, s, digestion))) => {
                let mut stats = stats_text(kind, s);
                if let Some((digestion, capacity)) = digestion.zip(kind.digestion_capacity()) {
                    stats.push_str(&format!(
                        "\nFutter für den nächsten Haufen · {}/{}",
                        digestion.food, capacity
                    ));
                }
                stats
            }
            (SidebarText::Stats, None) => stats_text(kind, &info.base),
            (SidebarText::Sell, Some((tw, _, _))) => {
                format!("Verkaufen (+{}$)", sell_value(tw.kind))
            }
            _ => continue,
        };
        set_text(&mut text, value);
    }
}
