use bevy::prelude::*;

/// Fruits from small (weak) to large (strong).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FruitKind {
    Grape,
    Strawberry,
    Banana,
    Apple,
    Pineapple,
    Watermelon,
}

pub struct FruitStats {
    pub hp: f32,
    pub speed: f32,
    pub reward: u32,
    /// Lives lost when this fruit reaches the end of the path.
    pub damage: u32,
    pub radius: f32,
    pub color: Color,
    /// On death the fruit splits into these smaller fruits.
    pub splits_into: Option<(FruitKind, u32)>,
}

impl FruitKind {
    pub const ALL: [FruitKind; 6] = [
        FruitKind::Grape,
        FruitKind::Strawberry,
        FruitKind::Banana,
        FruitKind::Apple,
        FruitKind::Pineapple,
        FruitKind::Watermelon,
    ];

    /// Large fruits (apple and up).
    pub fn is_big(self) -> bool {
        self >= FruitKind::Apple
    }

    pub fn food_weight(self) -> u32 {
        match self {
            Self::Grape => 1,
            Self::Strawberry => 2,
            Self::Banana => 3,
            Self::Apple => 4,
            Self::Pineapple => 6,
            Self::Watermelon => 8,
        }
    }

    pub fn stats(self) -> FruitStats {
        use FruitKind::*;
        match self {
            Grape => FruitStats {
                hp: 3.0,
                speed: 110.0,
                reward: 2,
                damage: 1,
                radius: 9.0,
                color: Color::srgb(0.5, 0.2, 0.6),
                splits_into: None,
            },
            Strawberry => FruitStats {
                hp: 6.0,
                speed: 95.0,
                reward: 3,
                damage: 2,
                radius: 12.0,
                color: Color::srgb(0.9, 0.15, 0.2),
                splits_into: Some((Grape, 1)),
            },
            Banana => FruitStats {
                hp: 10.0,
                speed: 125.0,
                reward: 4,
                damage: 3,
                radius: 14.0,
                color: Color::srgb(1.0, 0.9, 0.2),
                splits_into: Some((Strawberry, 1)),
            },
            Apple => FruitStats {
                hp: 18.0,
                speed: 80.0,
                reward: 5,
                damage: 4,
                radius: 16.0,
                color: Color::srgb(0.6, 0.85, 0.2),
                splits_into: Some((Banana, 2)),
            },
            Pineapple => FruitStats {
                hp: 35.0,
                speed: 65.0,
                reward: 8,
                damage: 6,
                radius: 19.0,
                color: Color::srgb(0.85, 0.6, 0.1),
                splits_into: Some((Apple, 2)),
            },
            Watermelon => FruitStats {
                hp: 120.0,
                speed: 40.0,
                reward: 25,
                damage: 10,
                radius: 26.0,
                color: Color::srgb(0.1, 0.5, 0.15),
                splits_into: Some((Pineapple, 3)),
            },
        }
    }
}

/// Combat stats of a tower.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct TowerStats {
    pub damage: f32,
    pub range: f32,
    /// Seconds between attacks or combos.
    pub cooldown: f32,
    pub projectile_speed: f32,
    /// Splash damage radius (0 = single target).
    pub splash: f32,
    /// Slow: (speed factor, duration in s).
    pub slow: Option<(f32, f32)>,
    /// How many fruits a projectile hits.
    pub pierce: u32,
    /// Projectiles per attack (at different targets).
    pub multishot: u32,
    /// Poison: (damage per second, duration in s).
    pub poison: Option<(f32, f32)>,
    /// Money paid at the end of each wave.
    pub income: u32,
    /// Extra damage share against large fruits (0.5 = +50 %).
    pub big_bonus: f32,
}

impl TowerStats {
    const fn base(damage: f32, range: f32, cooldown: f32, projectile_speed: f32) -> Self {
        Self {
            damage,
            range,
            cooldown,
            projectile_speed,
            splash: 0.0,
            slow: None,
            pierce: 1,
            multishot: 1,
            poison: None,
            income: 0,
            big_bonus: 0.0,
        }
    }
}

/// Animals acting as towers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimalKind {
    Monkey,
    Hippo,
    Giraffe,
    Elephant,
    Snake,
    Parrot,
}

pub struct AnimalInfo {
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: u32,
    pub sprite: &'static str,
    pub base: TowerStats,
}

impl AnimalKind {
    pub const ALL: [AnimalKind; 6] = [
        AnimalKind::Monkey,
        AnimalKind::Hippo,
        AnimalKind::Giraffe,
        AnimalKind::Elephant,
        AnimalKind::Snake,
        AnimalKind::Parrot,
    ];

    pub fn can_place_in_water(self) -> bool {
        self == Self::Hippo
    }

    pub fn digestion_capacity(self) -> Option<u32> {
        match self {
            Self::Parrot => Some(2),
            Self::Monkey => Some(3),
            Self::Giraffe => Some(4),
            Self::Elephant => Some(5),
            Self::Hippo => Some(7),
            Self::Snake => None,
        }
    }

    /// Width / height of the sprite.
    pub fn aspect(self) -> f32 {
        use AnimalKind::*;
        match self {
            Monkey => 336.0 / 285.0,
            Hippo => 294.0 / 293.0,
            Giraffe => 334.0 / 350.0,
            Elephant => 376.0 / 310.0,
            Snake => 284.0 / 321.0,
            Parrot => 284.0 / 285.0,
        }
    }

    pub fn info(self) -> AnimalInfo {
        use AnimalKind::*;
        match self {
            Monkey => AnimalInfo {
                name: "Affe",
                desc: "Wirft Nüsse und greift mit dem Schwanz Trauben, um sie zu fressen.",
                cost: 40,
                sprite: "animals/monkey.png",
                base: TowerStats::base(1.0, 130.0, 0.6, 450.0),
            },
            Hippo => AnimalInfo {
                name: "Nilpferd",
                desc: "Zwei schnelle Bisse, dann ein großer Flächenbiss. Schluckt Früchte, die direkt im Maul zerbissen werden.",
                cost: 100,
                sprite: "animals/hippo.png",
                base: TowerStats::base(3.0, 100.0, 2.0, 0.0),
            },
            Giraffe => AnimalInfo {
                name: "Giraffe",
                desc: "Zieht entfernte Früchte in ihren Schlagbereich und nascht in Angriffspausen Trauben und Erdbeeren.",
                cost: 80,
                sprite: "animals/giraffe.png",
                base: TowerStats::base(3.0, 245.0, 0.9, 300.0),
            },
            Elephant => AnimalInfo {
                name: "Elefant",
                desc: "Stampft, stößt mit den Stoßzähnen zu und frisst eine Frucht mit dem Rüssel.",
                cost: 120,
                sprite: "animals/elephant.png",
                base: TowerStats {
                    splash: 72.0,
                    ..TowerStats::base(3.0, 110.0, 1.8, 0.0)
                },
            },
            Snake => AnimalInfo {
                name: "Schlange",
                desc: "Vergiftet Früchte mit einem schnellen Biss. Würgt eine Frucht auf dem Weg, bis ihre äußere Schicht aufbricht.",
                cost: 60,
                sprite: "animals/snake.png",
                base: TowerStats {
                    slow: Some((0.6, 1.5)),
                    poison: Some((1.0, 2.0)),
                    ..TowerStats::base(0.5, 105.0, 0.9, 0.0)
                },
            },
            Parrot => AnimalInfo {
                name: "Papagei",
                desc: "Kreist um sein Nest, stürzt sich auf Früchte und schlägt mit den Flügeln zu.",
                cost: 70,
                sprite: "animals/parrot.png",
                base: TowerStats::base(1.5, 140.0, 0.65, 0.0),
            },
        }
    }
}
