use bevy::prelude::*;

/// Früchte von klein (schwach) nach groß (stark).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FruitKind {
    Grape,
    Strawberry,
    Banana,
    Apple,
    Pineapple,
    Watermelon,
}

pub struct FruitStats {
    #[allow(dead_code)] // für spätere UI-Anzeige
    pub name: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub reward: u32,
    pub radius: f32,
    pub color: Color,
    /// Beim Tod zerfällt die Frucht in diese kleineren Früchte.
    pub splits_into: Option<(FruitKind, u32)>,
}

impl FruitKind {
    pub fn stats(self) -> FruitStats {
        use FruitKind::*;
        match self {
            Grape => FruitStats {
                name: "Weintraube",
                hp: 3.0,
                speed: 110.0,
                reward: 2,
                radius: 9.0,
                color: Color::srgb(0.5, 0.2, 0.6),
                splits_into: None,
            },
            Strawberry => FruitStats {
                name: "Erdbeere",
                hp: 6.0,
                speed: 95.0,
                reward: 3,
                radius: 12.0,
                color: Color::srgb(0.9, 0.15, 0.2),
                splits_into: Some((Grape, 1)),
            },
            Banana => FruitStats {
                name: "Banane",
                hp: 10.0,
                speed: 125.0,
                reward: 4,
                radius: 14.0,
                color: Color::srgb(1.0, 0.9, 0.2),
                splits_into: Some((Strawberry, 1)),
            },
            Apple => FruitStats {
                name: "Apfel",
                hp: 18.0,
                speed: 80.0,
                reward: 5,
                radius: 16.0,
                color: Color::srgb(0.6, 0.85, 0.2),
                splits_into: Some((Banana, 2)),
            },
            Pineapple => FruitStats {
                name: "Ananas",
                hp: 35.0,
                speed: 65.0,
                reward: 8,
                radius: 19.0,
                color: Color::srgb(0.85, 0.6, 0.1),
                splits_into: Some((Apple, 2)),
            },
            Watermelon => FruitStats {
                name: "Wassermelone",
                hp: 120.0,
                speed: 40.0,
                reward: 25,
                radius: 26.0,
                color: Color::srgb(0.1, 0.5, 0.15),
                splits_into: Some((Pineapple, 3)),
            },
        }
    }
}

/// Tiere als Türme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimalKind {
    Monkey,
    Lion,
    Giraffe,
    Elephant,
    Turtle,
    Parrot,
}

pub struct AnimalStats {
    pub name: &'static str,
    pub cost: u32,
    pub damage: f32,
    pub range: f32,
    /// Sekunden zwischen Schüssen.
    pub cooldown: f32,
    pub projectile_speed: f32,
    /// Flächenschaden-Radius (0 = Einzelziel).
    pub splash: f32,
    /// Verlangsamung (Faktor, Dauer in s).
    pub slow: Option<(f32, f32)>,
    pub color: Color,
}

impl AnimalKind {
    pub const ALL: [AnimalKind; 6] = [
        AnimalKind::Monkey,
        AnimalKind::Lion,
        AnimalKind::Giraffe,
        AnimalKind::Elephant,
        AnimalKind::Turtle,
        AnimalKind::Parrot,
    ];

    pub fn stats(self) -> AnimalStats {
        use AnimalKind::*;
        match self {
            Monkey => AnimalStats {
                name: "Affe",
                cost: 40,
                damage: 1.0,
                range: 130.0,
                cooldown: 0.6,
                projectile_speed: 450.0,
                splash: 0.0,
                slow: None,
                color: Color::srgb(0.55, 0.35, 0.2),
            },
            Lion => AnimalStats {
                name: "Löwe",
                cost: 100,
                damage: 6.0,
                range: 100.0,
                cooldown: 1.0,
                projectile_speed: 500.0,
                splash: 0.0,
                slow: None,
                color: Color::srgb(0.9, 0.65, 0.2),
            },
            Giraffe => AnimalStats {
                name: "Giraffe",
                cost: 80,
                damage: 2.0,
                range: 300.0,
                cooldown: 1.2,
                projectile_speed: 700.0,
                splash: 0.0,
                slow: None,
                color: Color::srgb(0.95, 0.8, 0.35),
            },
            Elephant => AnimalStats {
                name: "Elefant",
                cost: 120,
                damage: 3.0,
                range: 120.0,
                cooldown: 1.8,
                projectile_speed: 300.0,
                splash: 60.0,
                slow: None,
                color: Color::srgb(0.6, 0.6, 0.65),
            },
            Turtle => AnimalStats {
                name: "Schildkröte",
                cost: 60,
                damage: 0.5,
                range: 120.0,
                cooldown: 0.9,
                projectile_speed: 350.0,
                splash: 0.0,
                slow: Some((0.5, 2.0)),
                color: Color::srgb(0.2, 0.55, 0.35),
            },
            Parrot => AnimalStats {
                name: "Papagei",
                cost: 70,
                damage: 0.7,
                range: 140.0,
                cooldown: 0.2,
                projectile_speed: 600.0,
                splash: 0.0,
                slow: None,
                color: Color::srgb(0.1, 0.7, 0.9),
            },
        }
    }
}
