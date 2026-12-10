//! Upgrade paths modelled after Bloons TD6:
//! every animal has 3 paths with 5 tiers each. One path may reach tier 5,
//! a second one tier 2, and the third stays locked.

use crate::config::{AnimalKind, TowerStats};

pub const MAX_TIER: u8 = 5;
/// Maximum tier of the secondary path.
pub const SECONDARY_MAX: u8 = 2;
/// Share of the money spent that is refunded when selling.
pub const SELL_RATE: f32 = 0.7;

#[derive(Clone, Copy, Debug)]
pub enum Effect {
    Damage(f32),
    DamageMul(f32),
    Range(f32),
    /// Multiplies the time between shots (lower = faster).
    Rate(f32),
    Splash(f32),
    /// Slow (factor, duration). The stronger factor and longer duration win.
    Slow(f32, f32),
    SlowTime(f32),
    Pierce(u32),
    Multishot(u32),
    /// Poison (damage per second adds up, duration takes the maximum).
    Poison(f32, f32),
    Income(u32),
    BigBonus(f32),
    ProjectileSpeed(f32),
}

pub struct Upgrade {
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: u32,
    pub effects: &'static [Effect],
}

const fn u(
    name: &'static str,
    cost: u32,
    desc: &'static str,
    effects: &'static [Effect],
) -> Upgrade {
    Upgrade {
        name,
        desc,
        cost,
        effects,
    }
}

type Paths = [[Upgrade; 5]; 3];

use Effect::*;

static MONKEY: Paths = [
    [
        u("Scharfe Nüsse", 60, "+1 Schaden", &[Damage(1.0)]),
        u("Kokosnüsse", 150, "+1 Schaden", &[Damage(1.0)]),
        u(
            "Kokos-Hagel",
            400,
            "Wirft 2 Nüsse gleichzeitig",
            &[Multishot(1)],
        ),
        u(
            "Kokos-Kanone",
            1200,
            "+3 Schaden, kleine Explosion",
            &[Damage(3.0), Splash(30.0)],
        ),
        u(
            "Kokos-König",
            4000,
            "Doppelter Schaden, +2 Nüsse",
            &[DamageMul(2.0), Multishot(2)],
        ),
    ],
    [
        u("Flinke Hände", 50, "Wirft 15 % schneller", &[Rate(0.85)]),
        u("Doppelwurf", 150, "Wirft 20 % schneller", &[Rate(0.8)]),
        u("Bananen-Rausch", 450, "Wirft 30 % schneller", &[Rate(0.7)]),
        u("Affenwirbel", 1500, "+2 Nüsse pro Wurf", &[Multishot(2)]),
        u(
            "Affen-Tornado",
            4500,
            "Doppelt so schnell, Nüsse durchschlagen",
            &[Rate(0.5), Pierce(2)],
        ),
    ],
    [
        u("Fernglas", 40, "+25 Reichweite", &[Range(25.0)]),
        u("Spitze Nüsse", 120, "Nüsse treffen 2 Früchte", &[Pierce(1)]),
        u("Baumkrone", 350, "+40 Reichweite", &[Range(40.0)]),
        u(
            "Dschungel-Händler",
            1000,
            "+30$ nach jeder Welle",
            &[Income(30)],
        ),
        u("Affen-Bank", 3500, "+120$ nach jeder Welle", &[Income(120)]),
    ],
];

static HIPPO: Paths = [
    [
        u("Kräftiger Biss", 120, "+3 Schaden", &[Damage(3.0)]),
        u("Mächtiger Biss", 300, "+5 Schaden", &[Damage(5.0)]),
        u(
            "Fruchtbrecher",
            700,
            "+50 % Schaden gegen große Früchte",
            &[BigBonus(0.5)],
        ),
        u(
            "Kieferbrecher",
            1800,
            "Doppelter Schaden",
            &[DamageMul(2.0)],
        ),
        u(
            "Fluss-König",
            5000,
            "2,5-facher Schaden, +100 % gegen große Früchte",
            &[DamageMul(2.5), BigBonus(1.0)],
        ),
    ],
    [
        u(
            "Wasserspritzer",
            150,
            "Trifft Früchte im Umkreis",
            &[Splash(25.0)],
        ),
        u("Große Welle", 350, "Größerer Umkreis", &[Splash(20.0)]),
        u(
            "Flutwelle",
            800,
            "Verlangsamt getroffene Früchte",
            &[Slow(0.7, 1.0)],
        ),
        u(
            "Strudel",
            2000,
            "+4 Schaden, viel größerer Umkreis",
            &[Damage(4.0), Splash(30.0)],
        ),
        u(
            "Tsunami",
            5500,
            "Riesiger Umkreis, +50 % Schaden",
            &[Splash(60.0), DamageMul(1.5)],
        ),
    ],
    [
        u("Gereizt", 100, "Greift 15 % schneller an", &[Rate(0.85)]),
        u("Wütend", 250, "Greift 20 % schneller an", &[Rate(0.8)]),
        u("Langer Atem", 600, "+30 Reichweite", &[Range(30.0)]),
        u("Raserei", 1600, "Greift 40 % schneller an", &[Rate(0.6)]),
        u(
            "Stampede",
            5000,
            "Doppelt so schnell, +2 Angriffe",
            &[Rate(0.5), Multishot(2)],
        ),
    ],
];

static GIRAFFE: Paths = [
    [
        u("Langer Hals", 80, "+60 Reichweite", &[Range(60.0)]),
        u("Präzision", 200, "+2 Schaden", &[Damage(2.0)]),
        u("Weitblick", 500, "+100 Reichweite", &[Range(100.0)]),
        u(
            "Kopfnuss",
            1400,
            "+6 Schaden, +50 % gegen große Früchte",
            &[Damage(6.0), BigBonus(0.5)],
        ),
        u(
            "Savannen-Scharfschütze",
            4500,
            "Dreifacher Schaden, sieht die ganze Karte",
            &[DamageMul(3.0), Range(1000.0)],
        ),
    ],
    [
        u(
            "Schnelles Kauen",
            90,
            "Schießt 15 % schneller",
            &[Rate(0.85)],
        ),
        u("Flinker Hals", 220, "Schießt 20 % schneller", &[Rate(0.8)]),
        u(
            "Turbo-Spucke",
            550,
            "Schnellere Geschosse, 20 % schneller",
            &[ProjectileSpeed(1.5), Rate(0.8)],
        ),
        u(
            "Durchschlag",
            1500,
            "Geschosse treffen 4 Früchte",
            &[Pierce(3)],
        ),
        u(
            "Hals-Peitsche",
            4800,
            "Schießt 2,5-mal so schnell",
            &[Rate(0.4)],
        ),
    ],
    [
        u(
            "Spucke",
            120,
            "Verlangsamt Früchte leicht",
            &[Slow(0.8, 1.0)],
        ),
        u(
            "Klebrige Spucke",
            300,
            "Verlangsamt stärker und länger",
            &[Slow(0.65, 1.5)],
        ),
        u(
            "Säure-Spucke",
            700,
            "Vergiftet Früchte",
            &[Poison(2.0, 3.0)],
        ),
        u("Giftspucke", 1800, "Starkes Gift", &[Poison(4.0, 3.0)]),
        u(
            "Saurer Regen",
            5000,
            "+3 Geschosse, sehr starkes Gift",
            &[Multishot(3), Poison(6.0, 3.0)],
        ),
    ],
];

static ELEPHANT: Paths = [
    [
        u("Schwerer Tritt", 150, "+2 Schaden", &[Damage(2.0)]),
        u("Erdbeben", 400, "Größerer Umkreis", &[Splash(25.0)]),
        u(
            "Beben-Wellen",
            900,
            "Verlangsamt getroffene Früchte",
            &[Slow(0.7, 1.0)],
        ),
        u("Erdspalter", 2200, "+8 Schaden", &[Damage(8.0)]),
        u(
            "Mammut",
            6000,
            "Doppelter Schaden, riesiger Umkreis",
            &[DamageMul(2.0), Splash(40.0)],
        ),
    ],
    [
        u(
            "Rüsselwasser",
            140,
            "Greift 15 % schneller an",
            &[Rate(0.85)],
        ),
        u("Druckstrahl", 320, "+30 Reichweite", &[Range(30.0)]),
        u(
            "Wasserschwall",
            800,
            "Greift 25 % schneller an",
            &[Rate(0.75)],
        ),
        u("Doppelrüssel", 2000, "+1 Angriff", &[Multishot(1)]),
        u(
            "Monsun",
            6000,
            "Doppelt so schnell, +2 Angriffe",
            &[Rate(0.5), Multishot(2)],
        ),
    ],
    [
        u("Erfahrung", 100, "+20 Reichweite", &[Range(20.0)]),
        u(
            "Trompeten",
            300,
            "+30 % Schaden gegen große Früchte",
            &[BigBonus(0.3)],
        ),
        u("Zirkusnummer", 800, "+25$ nach jeder Welle", &[Income(25)]),
        u(
            "Elefanten-Parade",
            2400,
            "+80$ nach jeder Welle",
            &[Income(80)],
        ),
        u(
            "Herdenführer",
            6500,
            "Doppelter Schaden, +40 Reichweite, +150$ pro Welle",
            &[DamageMul(2.0), Range(40.0), Income(150)],
        ),
    ],
];

static SNAKE: Paths = [
    [
        u("Giftzahn", 80, "+1 Gift pro Sekunde", &[Poison(1.0, 2.0)]),
        u(
            "Starkes Gift",
            220,
            "+2 Gift pro Sekunde, länger",
            &[Poison(2.0, 3.0)],
        ),
        u(
            "Lähmgift",
            500,
            "Verlangsamt viel stärker",
            &[Slow(0.4, 1.5)],
        ),
        u(
            "Nervengift",
            1500,
            "+6 Gift pro Sekunde, 4 s lang",
            &[Poison(6.0, 4.0)],
        ),
        u(
            "Königskobra",
            5000,
            "+15 Gift pro Sekunde",
            &[Poison(15.0, 4.0)],
        ),
    ],
    [
        u(
            "Würgegriff",
            70,
            "Verlangsamung hält 1 s länger",
            &[SlowTime(1.0)],
        ),
        u("Eisenkiefer", 200, "+2 Schaden", &[Damage(2.0)]),
        u("Mehrfachbiss", 550, "+1 Biss", &[Multishot(1)]),
        u(
            "Würgeschlange",
            1500,
            "Trifft 3 Früchte, +1 Biss",
            &[Pierce(2), Multishot(1)],
        ),
        u(
            "Anakonda",
            5200,
            "+10 Schaden, +3 Bisse",
            &[Damage(10.0), Multishot(3)],
        ),
    ],
    [
        u("Lauern", 60, "+25 Reichweite", &[Range(25.0)]),
        u(
            "Schnelle Zunge",
            180,
            "Greift 20 % schneller an",
            &[Rate(0.8)],
        ),
        u("Hypnose", 600, "Verlangsamt extrem", &[Slow(0.3, 1.5)]),
        u(
            "Giftwolke",
            1600,
            "Gift trifft Früchte im Umkreis",
            &[Splash(40.0)],
        ),
        u(
            "Basilisk",
            5000,
            "Lässt Früchte fast erstarren, riesige Giftwolke",
            &[Slow(0.15, 3.5), Splash(40.0)],
        ),
    ],
];

static PARROT: Paths = [
    [
        u("Scharfer Schnabel", 80, "+0,3 Schaden", &[Damage(0.3)]),
        u("Federhagel", 250, "+0,5 Schaden", &[Damage(0.5)]),
        u("Doppelfeder", 600, "+1 Feder pro Schuss", &[Multishot(1)]),
        u("Federsturm", 1700, "+2 Federn pro Schuss", &[Multishot(2)]),
        u(
            "Regenbogen-Sturm",
            5000,
            "Dreifacher Schaden",
            &[DamageMul(3.0)],
        ),
    ],
    [
        u("Höhenflug", 70, "+30 Reichweite", &[Range(30.0)]),
        u("Weitflug", 200, "+50 Reichweite", &[Range(50.0)]),
        u(
            "Spitze Federn",
            500,
            "Federn treffen 2 Früchte",
            &[Pierce(1)],
        ),
        u(
            "Sturzflug",
            1400,
            "Treffen 4 Früchte, schnellere Federn",
            &[Pierce(2), ProjectileSpeed(1.5)],
        ),
        u(
            "Adlerauge",
            4200,
            "+100 Reichweite, treffen 7 Früchte",
            &[Range(100.0), Pierce(3)],
        ),
    ],
    [
        u("Nachplappern", 90, "Schießt 15 % schneller", &[Rate(0.85)]),
        u("Schnattern", 240, "Schießt 20 % schneller", &[Rate(0.8)]),
        u(
            "Verkaufstalent",
            700,
            "+20$ nach jeder Welle",
            &[Income(20)],
        ),
        u(
            "Piratenpapagei",
            1900,
            "+60$ nach jeder Welle",
            &[Income(60)],
        ),
        u(
            "Goldfeder",
            5000,
            "+150$ pro Welle, 30 % schneller",
            &[Income(150), Rate(0.7)],
        ),
    ],
];

pub fn paths(kind: AnimalKind) -> &'static Paths {
    match kind {
        AnimalKind::Monkey => &MONKEY,
        AnimalKind::Hippo => &HIPPO,
        AnimalKind::Giraffe => &GIRAFFE,
        AnimalKind::Elephant => &ELEPHANT,
        AnimalKind::Snake => &SNAKE,
        AnimalKind::Parrot => &PARROT,
    }
}

/// Next buyable upgrade of a path, or `None` if maxed out or locked.
pub fn next_upgrade(kind: AnimalKind, tiers: [u8; 3], path: usize) -> Option<&'static Upgrade> {
    can_upgrade(tiers, path).then(|| &paths(kind)[path][tiers[path] as usize])
}

/// Can this path be upgraded by one more tier?
pub fn can_upgrade(tiers: [u8; 3], path: usize) -> bool {
    if tiers[path] >= MAX_TIER {
        return false;
    }
    let mut t = tiers;
    t[path] += 1;
    let used = t.iter().filter(|&&x| x > 0).count();
    let beyond_secondary = t.iter().filter(|&&x| x > SECONDARY_MAX).count();
    used <= 2 && beyond_secondary <= 1
}

/// Is the path permanently locked (not just maxed out)?
pub fn is_locked(tiers: [u8; 3], path: usize) -> bool {
    tiers[path] < MAX_TIER && !can_upgrade(tiers, path)
}

pub fn sell_value(spent: u32) -> u32 {
    (spent as f32 * SELL_RATE).round() as u32
}

/// Effective stats of an animal including all bought upgrades.
pub fn compute_stats(kind: AnimalKind, tiers: [u8; 3]) -> TowerStats {
    let mut s = kind.info().base;
    for (path, upgrades) in paths(kind).iter().enumerate() {
        for upgrade in &upgrades[..tiers[path] as usize] {
            for effect in upgrade.effects {
                apply(&mut s, *effect);
            }
        }
    }
    s
}

fn apply(s: &mut TowerStats, effect: Effect) {
    match effect {
        Damage(v) => s.damage += v,
        DamageMul(v) => s.damage *= v,
        Range(v) => s.range += v,
        Rate(v) => s.cooldown *= v,
        Splash(v) => s.splash += v,
        Slow(factor, secs) => {
            s.slow = Some(match s.slow {
                Some((f, t)) => (f.min(factor), t.max(secs)),
                None => (factor, secs),
            })
        }
        SlowTime(v) => {
            if let Some((_, t)) = &mut s.slow {
                *t += v;
            }
        }
        Pierce(v) => s.pierce += v,
        Multishot(v) => s.multishot += v,
        Poison(dps, secs) => {
            s.poison = Some(match s.poison {
                Some((d, t)) => (d + dps, t.max(secs)),
                None => (dps, secs),
            })
        }
        Income(v) => s.income += v,
        BigBonus(v) => s.big_bonus += v,
        ProjectileSpeed(v) => s.projectile_speed *= v,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_tiers_always_allowed() {
        for path in 0..3 {
            assert!(can_upgrade([0, 0, 0], path));
        }
    }

    #[test]
    fn third_path_locked_after_two_used() {
        assert!(!can_upgrade([1, 1, 0], 2));
        assert!(is_locked([1, 1, 0], 2));
    }

    #[test]
    fn only_one_path_beyond_tier_two() {
        assert!(can_upgrade([2, 2, 0], 0));
        assert!(!can_upgrade([3, 2, 0], 1));
        assert!(can_upgrade([5, 1, 0], 1));
        assert!(!can_upgrade([5, 2, 0], 1));
    }

    #[test]
    fn max_tier_not_locked_but_done() {
        assert!(!can_upgrade([5, 0, 0], 0));
        assert!(!is_locked([5, 0, 0], 0));
    }

    #[test]
    fn stats_apply_upgrades() {
        let s = compute_stats(AnimalKind::Monkey, [2, 0, 1]);
        assert_eq!(s.damage, 3.0);
        assert_eq!(s.range, 155.0);
    }

    #[test]
    fn all_animals_have_rising_costs() {
        for kind in AnimalKind::ALL {
            for path in paths(kind) {
                assert!(path.windows(2).all(|w| w[0].cost < w[1].cost), "{kind:?}");
            }
        }
    }

    #[test]
    fn sell_returns_seventy_percent() {
        assert_eq!(sell_value(100), 70);
    }
}
