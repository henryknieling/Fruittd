//! Minimal localization for the menus (German and English).

use bevy::prelude::*;

use crate::config::AnimalKind;
use crate::settings::Settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    De,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "de" => Some(Lang::De),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

/// A translatable text.
#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    Tagline,
    Play,
    Settings,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Quit,
    Credits,
    CreditsText,
    Back,
    BestWave(u32),
    NewRecord,
    Audio,
    Master,
    Music,
    Sfx,
    UiSounds,
    AudioHint,
    Display,
    Fullscreen,
    On,
    Off,
    Language,
    Paused,
    Resume,
    MainMenu,
    GameOver,
    PlayAgain,
    Survived(u32),
    Cost(u32),
    AnimalName(AnimalKind),
    AnimalDesc(AnimalKind),
    AnimalsTitle,
    Damage,
    Range,
    Speed,
    /// Strength number 0 or 1.
    Strength(AnimalKind, usize),
    Weakness(AnimalKind, usize),
    AnimalLore(AnimalKind),
    PathNames(AnimalKind),
    UpgradePaths,
    Strengths,
    Weaknesses,
    Hotkey(usize),
    ClickForDetails,
    Splash,
    Slow,
    Poison,
}

pub fn tr(key: &Key, lang: Lang) -> String {
    use Key::*;
    let de = lang == Lang::De;
    let pick = |d: &str, e: &str| if de { d } else { e }.to_string();
    match key {
        Tagline => pick(
            "Die Tiere verteidigen ihr Zuhause gegen die Früchte!",
            "The animals defend their home against the fruits!",
        ),
        Play => pick("Spielen", "Play"),
        Settings => pick("Einstellungen", "Settings"),
        Quit => pick("Beenden", "Quit"),
        Credits => pick("Credits", "Credits"),
        AnimalsTitle => pick("Die Verteidiger", "The defenders"),
        Damage => pick("Schaden", "Damage"),
        Range => pick("Reichweite", "Range"),
        Speed => pick("Tempo", "Speed"),
        Splash => pick("Flächenschaden", "Splash damage"),
        Slow => pick("Verlangsamt", "Slows"),
        Poison => pick("Gift", "Poison"),
        Strength(kind, i) => {
            let (d, e) = strengths(*kind)[*i];
            pick(d, e)
        }
        Weakness(kind, i) => {
            let (d, e) = weaknesses(*kind)[*i];
            pick(d, e)
        }
        AnimalLore(kind) => {
            let (d, e) = lore(*kind);
            pick(d, e)
        }
        PathNames(kind) => {
            if de {
                kind.info().path_names.join("  ·  ")
            } else {
                path_names_en(*kind).join("  ·  ")
            }
        }
        UpgradePaths => pick("Upgrade-Pfade", "Upgrade paths"),
        Strengths => pick("Stärken", "Strengths"),
        Weaknesses => pick("Schwächen", "Weaknesses"),
        Hotkey(n) => {
            if de {
                format!("Taste {n}")
            } else {
                format!("Key {n}")
            }
        }
        ClickForDetails => pick("Klicken für Details", "Click for details"),
        CreditsText => pick(
            "Tiergrafiken: Kenney Animal Pack (CC0)\nSchrift: Fira Sans (SIL OFL)\nEngine: Bevy",
            "Animal art: Kenney Animal Pack (CC0)\nFont: Fira Sans (SIL OFL)\nEngine: Bevy",
        ),
        Back => pick("Zurück", "Back"),
        BestWave(n) => {
            if de {
                format!("Beste Welle: {n}")
            } else {
                format!("Best wave: {n}")
            }
        }
        NewRecord => pick("Neuer Rekord!", "New record!"),
        Audio => pick("Audio", "Audio"),
        Master => pick("Gesamt", "Master"),
        Music => pick("Musik", "Music"),
        Sfx => pick("Spiel", "Game"),
        UiSounds => pick("Menüs", "Menus"),
        AudioHint => pick(
            "Musik und Sounds sind selbst erzeugt und frei nutzbar.",
            "All music and sounds are self-made and free to use.",
        ),
        Display => pick("Anzeige", "Display"),
        Fullscreen => pick("Vollbild", "Fullscreen"),
        On => pick("An", "On"),
        Off => pick("Aus", "Off"),
        Language => pick("Sprache", "Language"),
        Paused => pick("Pause", "Paused"),
        Resume => pick("Weiter", "Resume"),
        MainMenu => pick("Hauptmenü", "Main menu"),
        GameOver => pick("Game Over", "Game Over"),
        PlayAgain => pick("Nochmal spielen", "Play again"),
        Survived(n) => {
            if de {
                format!("Du hast {n} Wellen überlebt.")
            } else {
                format!("You survived {n} waves.")
            }
        }
        Cost(c) => {
            if de {
                format!("Kosten: {c}")
            } else {
                format!("Cost: {c}")
            }
        }
        AnimalName(kind) => {
            if de {
                kind.info().name.to_string()
            } else {
                animal_en(*kind).0.to_string()
            }
        }
        AnimalDesc(kind) => {
            if de {
                kind.info().desc.to_string()
            } else {
                animal_en(*kind).1.to_string()
            }
        }
    }
}

type Text2 = (&'static str, &'static str);

fn strengths(kind: AnimalKind) -> [Text2; 2] {
    match kind {
        AnimalKind::Monkey => [
            ("Günstig und vielseitig", "Cheap and versatile"),
            ("Upgrade-Pfad für Einkommen", "Upgrade path for income"),
        ],
        AnimalKind::Hippo => [
            ("Höchster Schaden pro Treffer", "Highest damage per hit"),
            ("Zerlegt große Früchte schnell", "Breaks big fruits quickly"),
        ],
        AnimalKind::Giraffe => [
            ("Riesige Reichweite", "Huge range"),
            (
                "Deckt fast das ganze Feld ab",
                "Covers almost the whole field",
            ),
        ],
        AnimalKind::Elephant => [
            ("Trifft ganze Gruppen", "Hits whole groups"),
            ("Stark gegen dichte Wellen", "Strong against dense waves"),
        ],
        AnimalKind::Snake => [
            ("Bremst und vergiftet Früchte", "Slows and poisons fruits"),
            (
                "Unterstützt alle anderen Tiere",
                "Supports every other animal",
            ),
        ],
        AnimalKind::Parrot => [
            ("Extrem hohe Feuerrate", "Extremely fast fire rate"),
            (
                "Stark gegen viele kleine Früchte",
                "Great against many small fruits",
            ),
        ],
    }
}

fn weaknesses(kind: AnimalKind) -> [Text2; 2] {
    match kind {
        AnimalKind::Monkey => [
            ("Schwach gegen große Früchte", "Weak against big fruits"),
            ("Nur mittlere Reichweite", "Only medium range"),
        ],
        AnimalKind::Hippo => [
            ("Sehr kurze Reichweite", "Very short range"),
            ("Teuer in der Anschaffung", "Expensive to buy"),
        ],
        AnimalKind::Giraffe => [
            ("Langsam und wenig Schaden", "Slow with little damage"),
            ("Schwach gegen große Gruppen", "Weak against large groups"),
        ],
        AnimalKind::Elephant => [
            (
                "Teuer, sehr langsame Angriffe",
                "Expensive, very slow attacks",
            ),
            (
                "Schwach gegen einzelne Früchte",
                "Weak against single fruits",
            ),
        ],
        AnimalKind::Snake => [
            ("Kaum direkter Schaden", "Barely any direct damage"),
            (
                "Braucht Partner für echten Schaden",
                "Needs partners for real damage",
            ),
        ],
        AnimalKind::Parrot => [
            ("Wenig Schaden pro Feder", "Little damage per feather"),
            ("Mäßig gegen große Früchte", "Mediocre against big fruits"),
        ],
    }
}

fn lore(kind: AnimalKind) -> Text2 {
    match kind {
        AnimalKind::Monkey => (
            "Der Affe ist flink, neugierig und immer zur Stelle. Mit seinem Vorrat an Nüssen wirft er schnell und zuverlässig auf alles, was den Weg entlangrollt. Ideal für den Start: Er ist günstig und wird über den Handel-Pfad sogar zur Geldquelle.",
            "The monkey is nimble, curious and always ready. With his stash of nuts he throws quickly and reliably at anything rolling down the path. Perfect for the start: he is cheap and can even become a money maker through the Trade path.",
        ),
        AnimalKind::Hippo => (
            "Das Nilpferd wirkt gemütlich, doch kommt eine Frucht zu nah, schlägt es mit enormer Wucht zu. Kein Tier richtet mit einem einzelnen Treffer mehr Schaden an. Stell es an eine Kurve, wo die Früchte lange in seiner Nähe bleiben.",
            "The hippo looks lazy, but when a fruit comes too close it strikes with enormous force. No animal deals more damage with a single hit. Place it at a bend where fruits stay near it for a long time.",
        ),
        AnimalKind::Giraffe => (
            "Von ganz oben behält die Giraffe das gesamte Spielfeld im Blick. Ihre Reichweite ist unerreicht, dafür trifft sie eher sanft und braucht Zeit zwischen den Schüssen. Perfekt, um Früchte früh anzuknabbern und Lücken zu schließen.",
            "From high above, the giraffe keeps an eye on the entire field. Its range is unmatched, but it hits softly and needs time between shots. Perfect for chipping at fruits early and closing gaps in your defense.",
        ),
        AnimalKind::Elephant => (
            "Wenn der Elefant stampft, bebt der Boden, und jede Frucht in der Nähe bekommt etwas ab. Sein Flächenschaden macht ihn zum Albtraum für dichte Gruppen. Er ist teuer und langsam, aber gegen große Wellen unverzichtbar.",
            "When the elephant stomps, the ground shakes and every fruit nearby takes a hit. Its splash damage makes it a nightmare for dense groups. It is expensive and slow, but essential against big waves.",
        ),
        AnimalKind::Snake => (
            "Die Schlange lauert geduldig am Wegesrand. Ihr Biss macht kaum direkten Schaden, aber das Gift wirkt nach und getroffene Früchte werden spürbar langsamer. So verschafft sie allen anderen Tieren mehr Zeit zum Angreifen.",
            "The snake lurks patiently by the path. Its bite deals little direct damage, but the poison keeps working and hit fruits slow down noticeably. That buys every other animal more time to attack.",
        ),
        AnimalKind::Parrot => (
            "Der Papagei ist ein bunter Wirbelwind: Er feuert Federn schneller als jedes andere Tier. Jede einzelne Feder ist schwach, doch die Masse macht's. Besonders stark gegen viele kleine Früchte wie Trauben und Erdbeeren.",
            "The parrot is a colorful whirlwind: it fires feathers faster than any other animal. Each feather is weak, but quantity wins. Especially strong against swarms of small fruits like grapes and strawberries.",
        ),
    }
}

fn path_names_en(kind: AnimalKind) -> [&'static str; 3] {
    match kind {
        AnimalKind::Monkey => ["Throwing arm", "Speed", "Trade"],
        AnimalKind::Hippo => ["Power", "Wave", "Rage"],
        AnimalKind::Giraffe => ["Sharpshooter", "Quickness", "Spit"],
        AnimalKind::Elephant => ["Stomp", "Trunk", "Herd"],
        AnimalKind::Snake => ["Venom", "Squeeze", "Ambush"],
        AnimalKind::Parrot => ["Firepower", "Flight", "Chatter"],
    }
}

fn animal_en(kind: AnimalKind) -> (&'static str, &'static str) {
    match kind {
        AnimalKind::Monkey => ("Monkey", "Cheap all-rounder, throws nuts."),
        AnimalKind::Hippo => ("Hippo", "Very strong, but short range."),
        AnimalKind::Giraffe => ("Giraffe", "Huge range, little damage."),
        AnimalKind::Elephant => ("Elephant", "Stomps and hits every fruit in an area."),
        AnimalKind::Snake => ("Snake", "Poisons and slows fruits."),
        AnimalKind::Parrot => ("Parrot", "Shoots small feathers very fast."),
    }
}

/// Text that follows the selected language.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Tr(pub Key);

/// Text bundle in the current language.
pub fn t(key: Key, lang: Lang, size: f32) -> impl Bundle {
    (
        Text::new(tr(&key, lang)),
        TextFont::from_font_size(size),
        Tr(key),
    )
}

pub struct I18nPlugin;

impl Plugin for I18nPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_texts);
    }
}

fn update_texts(settings: Res<Settings>, mut texts: Query<(Ref<Tr>, &mut Text)>) {
    let lang_changed = settings.is_changed();
    for (key, mut text) in &mut texts {
        if lang_changed || key.is_changed() {
            crate::ui::set_text(&mut text, tr(&key.0, settings.lang));
        }
    }
}
