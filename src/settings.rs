//! Player settings and the high score, saved in localStorage (web) or a file (desktop).

use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};

use crate::{GameState, i18n::Lang, wave::Waves};

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Settings {
    /// Volumes from 0.0 to 1.0.
    pub master: f32,
    pub music: f32,
    pub sfx: f32,
    pub fullscreen: bool,
    pub lang: Lang,
    /// Highest wave survived.
    pub best_wave: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master: 0.8,
            music: 0.7,
            sfx: 0.8,
            fullscreen: false,
            lang: Lang::De,
            best_wave: 0,
        }
    }
}

impl Settings {
    fn serialize(&self) -> String {
        format!(
            "master={}\nmusic={}\nsfx={}\nfullscreen={}\nlang={}\nbest_wave={}\n",
            self.master,
            self.music,
            self.sfx,
            self.fullscreen,
            self.lang.code(),
            self.best_wave
        )
    }

    /// Unknown or broken entries keep their default value.
    fn deserialize(data: &str) -> Self {
        let mut s = Self::default();
        for (key, value) in data.lines().filter_map(|l| l.split_once('=')) {
            let volume = || value.parse::<f32>().ok().map(|v| v.clamp(0.0, 1.0));
            match key.trim() {
                "master" => s.master = volume().unwrap_or(s.master),
                "music" => s.music = volume().unwrap_or(s.music),
                "sfx" => s.sfx = volume().unwrap_or(s.sfx),
                "fullscreen" => s.fullscreen = value == "true",
                "lang" => s.lang = Lang::from_code(value).unwrap_or(s.lang),
                "best_wave" => s.best_wave = value.parse().unwrap_or(0),
                _ => {}
            }
        }
        s
    }

    pub fn music_volume(&self) -> Volume {
        Volume::Linear(self.master * self.music)
    }

    pub fn sfx_volume(&self) -> Volume {
        Volume::Linear(self.master * self.sfx)
    }
}

/// Set when the last game beat the high score.
#[derive(Resource, Default)]
pub struct NewRecord(pub bool);

/// Audio channels. Spawn sounds with one of these markers so they follow
/// the volume settings, e.g. `(AudioPlayer(handle), Sfx, PlaybackSettings::DESPAWN)`.
#[derive(Component)]
#[allow(dead_code, reason = "audio scaffolding, no sounds yet")]
pub struct Music;

#[derive(Component)]
#[allow(dead_code, reason = "audio scaffolding, no sounds yet")]
pub struct Sfx;

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(load())
            .init_resource::<NewRecord>()
            .add_systems(Startup, apply_startup_fullscreen)
            .add_systems(OnEnter(GameState::GameOver), record_best_wave)
            .add_systems(
                Update,
                (save, apply_fullscreen, apply_volume).run_if(resource_changed::<Settings>),
            )
            .add_systems(Update, init_volume);
    }
}

fn record_best_wave(
    waves: Res<Waves>,
    mut settings: ResMut<Settings>,
    mut record: ResMut<NewRecord>,
) {
    let survived = waves.number.saturating_sub(1);
    record.0 = survived > settings.best_wave;
    if record.0 {
        settings.best_wave = survived;
    }
}

fn fullscreen_mode(on: bool) -> WindowMode {
    if on {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}

/// Browsers only allow fullscreen after a click, so the saved value is only
/// applied on desktop.
fn apply_startup_fullscreen(
    settings: Res<Settings>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    if cfg!(not(target_arch = "wasm32")) {
        window.mode = fullscreen_mode(settings.fullscreen);
    }
}

fn apply_fullscreen(settings: Res<Settings>, mut window: Single<&mut Window, With<PrimaryWindow>>) {
    let mode = fullscreen_mode(settings.fullscreen);
    if window.mode != mode {
        window.mode = mode;
    }
}

fn apply_volume(
    settings: Res<Settings>,
    mut music: Query<&mut AudioSink, (With<Music>, Without<Sfx>)>,
    mut sfx: Query<&mut AudioSink, (With<Sfx>, Without<Music>)>,
) {
    for mut sink in &mut music {
        sink.set_volume(settings.music_volume());
    }
    for mut sink in &mut sfx {
        sink.set_volume(settings.sfx_volume());
    }
}

/// Gives newly started sounds the volume of their channel.
fn init_volume(
    settings: Res<Settings>,
    mut sinks: Query<
        (&mut AudioSink, Has<Music>),
        (Or<(With<Music>, With<Sfx>)>, Added<AudioSink>),
    >,
) {
    for (mut sink, is_music) in &mut sinks {
        sink.set_volume(if is_music {
            settings.music_volume()
        } else {
            settings.sfx_volume()
        });
    }
}

fn save(settings: Res<Settings>) {
    if !settings.is_added() {
        storage::write(&settings.serialize());
    }
}

fn load() -> Settings {
    storage::read()
        .map(|data| Settings::deserialize(&data))
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
mod storage {
    const KEY: &str = "fruittd_settings";

    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn read() -> Option<String> {
        local_storage()?.get_item(KEY).ok().flatten()
    }

    pub fn write(data: &str) {
        if let Some(storage) = local_storage() {
            let _ = storage.set_item(KEY, data);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::path::PathBuf;

    fn path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
        Some(PathBuf::from(base).join(".fruittd_settings"))
    }

    pub fn read() -> Option<String> {
        std::fs::read_to_string(path()?).ok()
    }

    pub fn write(data: &str) {
        if let Some(path) = path()
            && let Err(e) = std::fs::write(&path, data)
        {
            bevy::log::warn!("Could not save settings to {path:?}: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip() {
        let s = Settings {
            master: 0.5,
            music: 0.25,
            sfx: 1.0,
            fullscreen: true,
            lang: Lang::En,
            best_wave: 17,
        };
        assert_eq!(Settings::deserialize(&s.serialize()), s);
    }

    #[test]
    fn broken_settings_fall_back_to_defaults() {
        let s = Settings::deserialize("master=abc\nlang=xx\nmusic=5\nfoo");
        assert_eq!(s.master, Settings::default().master);
        assert_eq!(s.lang, Lang::De);
        assert_eq!(s.music, 1.0);
    }
}
