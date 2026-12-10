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
        Sfx => pick("Effekte", "Effects"),
        AudioHint => pick(
            "Musik und Sounds folgen in einem späteren Update.",
            "Music and sounds will arrive in a later update.",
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
