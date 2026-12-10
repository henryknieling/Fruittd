use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::audio::{PlaySfx, Sfx};

use super::{BUTTON_BG, GOLD, PANEL_BG, UiButton, set_text, shop::HoveredShop, spawn_button, text};
use crate::{
    HiddenInMenu,
    config::{AnimalKind, TowerStats},
    economy::Bank,
    map::SIDEBAR_WIDTH,
    tower::{AnimalSprites, Placing, SelectedTower, Tower, buy_upgrade, sell_tower},
    upgrades::{MAX_TIER, can_upgrade, is_locked, next_upgrade, sell_value},
};

const SELL_BG: Color = Color::srgb(0.6, 0.25, 0.2);
const PIP_BOUGHT: Color = GOLD;
const PIP_OPEN: Color = Color::srgb(0.45, 0.45, 0.45);
const PIP_LOCKED: Color = Color::srgb(0.25, 0.15, 0.15);

/// All sidebar texts, so a single system can fill them.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum SidebarText {
    Title,
    Desc,
    Stats,
    Help,
    PathTitle(usize),
    Upgrade(usize),
    Sell,
}

/// Sections that are shown or hidden depending on the selection.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Section {
    Animal,
    Upgrades,
    Help,
}

#[derive(Component)]
struct SidebarImage;

#[derive(Component)]
struct Pip {
    path: usize,
    tier: u8,
}

#[derive(Component)]
struct UpgradeButton(usize);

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

    // Upgrade paths and selling (only with a selected tower).
    let upgrades = commands
        .spawn((
            Section::Upgrades,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    for path in 0..3 {
        let row = commands
            .spawn((
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    margin: UiRect::top(px(4)),
                    ..default()
                },
                ChildOf(upgrades),
            ))
            .id();
        commands.spawn((SidebarText::PathTitle(path), text("", 16.0), ChildOf(row)));
        let pips = commands
            .spawn((
                Node {
                    column_gap: px(3),
                    ..default()
                },
                ChildOf(row),
            ))
            .id();
        for tier in 0..MAX_TIER {
            commands.spawn((
                Pip { path, tier },
                Node {
                    width: px(14),
                    height: px(14),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(PIP_OPEN),
                ChildOf(pips),
            ));
        }
        spawn_button(
            &mut commands,
            upgrades,
            (SidebarText::Upgrade(path), text("", 14.0)),
            BUTTON_BG,
        )
        .insert(UpgradeButton(path))
        .observe(
            move |click: On<PointerClick>,
                  selected: Res<SelectedTower>,
                  mut bank: ResMut<Bank>,
                  mut towers: Query<(&mut Tower, &mut TowerStats)>,
                  mut sfx: MessageWriter<PlaySfx>| {
                if click.button != PointerButton::Primary {
                    return;
                }
                if let Some((mut tower, mut stats)) =
                    selected.0.and_then(|e| towers.get_mut(e).ok())
                {
                    let ok = buy_upgrade(&mut tower, &mut stats, &mut bank, path);
                    sfx.write(PlaySfx(if ok { Sfx::Upgrade } else { Sfx::Denied }));
                }
            },
        );
    }

    let sell = spawn_button(
        &mut commands,
        upgrades,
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

fn stats_text(s: &TowerStats) -> String {
    let mut lines = vec![
        format!("Schaden: {}", fmt_num(s.damage)),
        format!("Reichweite: {}", fmt_num(s.range)),
        format!("Angriffe/s: {}", fmt_num(1.0 / s.cooldown)),
    ];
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
Klicke ein platziertes Tier an, um Upgrades zu kaufen oder es zu verkaufen.\n\n\
Jedes Tier hat 3 Upgrade-Pfade. Ein Pfad kann bis Stufe 5, ein zweiter bis Stufe 2 ausgebaut werden.\n\n\
Starte die nächste Welle oben rechts oder mit der Leertaste.\n\n\
Esc / Rechtsklick: Auswahl abbrechen";

fn update_sidebar(
    selected: Res<SelectedTower>,
    placing: Res<Placing>,
    hovered: Res<HoveredShop>,
    bank: Res<Bank>,
    sprites: Res<AnimalSprites>,
    towers: Query<(&Tower, &TowerStats)>,
    mut texts: Query<(&SidebarText, &mut Text)>,
    mut sections: Query<(&Section, &mut Node)>,
    mut image: Single<&mut ImageNode, With<SidebarImage>>,
    mut pips: Query<(&Pip, &mut BackgroundColor)>,
    mut buttons: Query<(&UpgradeButton, &mut UiButton)>,
) {
    let tower = selected.0.and_then(|e| towers.get(e).ok());
    let kind: Option<AnimalKind> = tower.map(|(t, _)| t.kind).or(hovered.0).or(placing.0);

    for (section, mut node) in &mut sections {
        let visible = match section {
            Section::Animal => kind.is_some(),
            Section::Upgrades => tower.is_some(),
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
            (SidebarText::Desc, None) => format!(
                "{}\nKosten: {}$\nPfade: {}",
                info.desc,
                info.cost,
                info.path_names.join(", ")
            ),
            (SidebarText::Stats, Some((_, s))) => stats_text(s),
            (SidebarText::Stats, None) => stats_text(&info.base),
            (SidebarText::PathTitle(p), _) => info.path_names[p].to_string(),
            (SidebarText::Upgrade(p), Some((tw, _))) => match next_upgrade(kind, tw.tiers, p) {
                Some(u) => format!("{} – {}$\n{}", u.name, u.cost, u.desc),
                None if tw.tiers[p] >= MAX_TIER => "Voll ausgebaut".into(),
                None => "Gesperrt".into(),
            },
            (SidebarText::Sell, Some((tw, _))) => {
                format!("Verkaufen (+{}$)", sell_value(tw.spent))
            }
            _ => continue,
        };
        set_text(&mut text, value);
    }

    let Some((tw, _)) = tower else {
        return;
    };
    for (pip, mut bg) in &mut pips {
        let color = if pip.tier < tw.tiers[pip.path] {
            PIP_BOUGHT
        } else if is_locked(tw.tiers, pip.path)
            || (pip.tier == tw.tiers[pip.path] && !can_upgrade(tw.tiers, pip.path))
        {
            PIP_LOCKED
        } else {
            PIP_OPEN
        };
        if bg.0 != color {
            bg.0 = color;
        }
    }
    for (btn, mut ui) in &mut buttons {
        let enabled = next_upgrade(kind, tw.tiers, btn.0).is_some_and(|u| bank.money >= u.cost);
        if ui.enabled != enabled {
            ui.enabled = enabled;
        }
    }
}
