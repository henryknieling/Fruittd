# Fruittd 🍇🦛

Ein Tower-Defense-Spiel in Rust mit [Bevy](https://bevyengine.org/) 0.20, spielbar im Browser (WebAssembly) und auf dem Desktop.

Früchte rollen über den Weg, deine Tiere halten sie auf. Jede Frucht, die das Ende erreicht, kostet Leben. Je größer die Frucht, desto mehr.

## Voraussetzungen

- [Rust](https://rustup.rs/), Edition 2024
- WASM-Target: `rustup target add wasm32-unknown-unknown`
- [trunk](https://trunkrs.dev/): `cargo install trunk --locked`
- [just](https://github.com/casey/just): `brew install just`

## Befehle

| Befehl | Beschreibung |
|---|---|
| `just run` | führt `format`, `check` und `test` aus und startet dann das Spiel im Browser |
| `just format` | formatiert den Code mit `cargo fmt` |
| `just check` | `cargo check` und `cargo clippy`, Warnungen gelten als Fehler |
| `just test` | führt die Tests aus |

Ohne `just` geht es auch direkt:

```sh
trunk serve --open     # Browser
cargo run              # Desktop
trunk build --release  # Release-Build nach dist/
```

## Spielablauf

1. Im Hauptmenü auf **Spiel starten** klicken.
2. In der **Pause** Tiere kaufen und platzieren.
3. Die nächste **Welle** mit dem Knopf oben oder der **Leertaste** starten.
4. Nach jeder Welle gibt es einen Bonus (50$ + 10$ × Welle) und das Einkommen deiner Tiere. Dann ist wieder Pause.
5. Bei 0 Leben ist das Spiel vorbei. Danach kannst du direkt neu starten.

Du startest mit **200$** und **10 Herzen** (20 Leben, ein halbes Herz = 1 Leben).

### Steuerung

| Eingabe | Aktion |
|---|---|
| Klick auf Tier-Karte unten oder `1`–`6` | Tier zum Platzieren auswählen |
| Linksklick aufs Spielfeld | Tier platzieren (Vorschau ist rot, wenn es nicht geht) |
| Linksklick auf ein Tier | Tier auswählen: Werte, Upgrades und Verkaufen in der Seitenleiste |
| `Leertaste` | nächste Welle starten |
| `Esc` / Rechtsklick | Auswahl abbrechen |
| `Esc` (ohne Auswahl) / `P` | Pausemenü mit Einstellungen |
| `Enter` im Hauptmenü | Spiel starten |

Tiere dürfen nicht auf den Weg und nicht auf ein anderes Tier gesetzt werden.

## Früchte (Gegner)

Größere Früchte sind zäher, verursachen mehr Schaden und zerfallen beim Tod in kleinere.

| Frucht | Leben | Tempo | Belohnung | Schaden | Zerfällt in |
|---|---|---|---|---|---|
| Weintraube | 3 | 110 | 2$ | 1 | – |
| Erdbeere | 6 | 95 | 3$ | 2 | 1× Weintraube |
| Banane | 10 | 125 | 4$ | 3 | 1× Erdbeere |
| Apfel | 18 | 80 | 5$ | 4 | 2× Banane |
| Ananas | 35 | 65 | 8$ | 6 | 2× Apfel |
| Wassermelone | 120 | 40 | 25$ | 10 | 3× Ananas |

Neue Früchte kommen in diesen Wellen dazu:

| Frucht | ab Welle |
|---|---|
| Erdbeere | 2 |
| Banane | 4 |
| Apfel | 6 |
| Ananas | 8 |
| Wassermelone (Boss) | jede 10. Welle |

## Tiere (Türme)

| Taste | Tier | Kosten | Schaden | Reichweite | Angriffe/s | Besonderheit |
|---|---|---|---|---|---|---|
| 1 | Affe | 40$ | 1 | 130 | 1,7 | günstiger Allrounder |
| 2 | Nilpferd | 100$ | 6 | 100 | 1 | sehr stark, kurze Reichweite |
| 3 | Giraffe | 80$ | 2 | 300 | 0,8 | riesige Reichweite |
| 4 | Elefant | 120$ | 3 | 120 | 0,6 | Flächenschaden (Radius 60) |
| 5 | Schlange | 60$ | 0,5 | 120 | 1,1 | vergiftet und verlangsamt |
| 6 | Papagei | 70$ | 0,7 | 140 | 5 | sehr schnelle Schüsse |

Jedes Tier zielt auf die Frucht in Reichweite, die am weitesten gekommen ist. Beim Verkaufen gibt es 70 % des insgesamt ausgegebenen Geldes zurück.

## Upgrades

Wie in Bloons TD6 hat jedes Tier **3 Upgrade-Pfade mit je 5 Stufen**:

- Ein Pfad kann bis **Stufe 5** ausgebaut werden.
- Ein zweiter Pfad bis **Stufe 2**.
- Der dritte Pfad bleibt dann **gesperrt**.

| Tier | Pfad 1 | Pfad 2 | Pfad 3 |
|---|---|---|---|
| Affe | Wurfarm (Schaden, mehr Nüsse) | Tempo (Angriffsgeschwindigkeit) | Handel (Reichweite, Einkommen) |
| Nilpferd | Kraft (Schaden, Bonus gegen große Früchte) | Welle (Flächenschaden, Verlangsamung) | Wut (Tempo, Stampede) |
| Giraffe | Scharfschütze (Reichweite, Schaden) | Schnelligkeit (Tempo, Durchschlag) | Spucke (Verlangsamung, Gift) |
| Elefant | Stampfen (Schaden, Fläche) | Rüssel (Tempo, mehrere Angriffe) | Herde (Bonus gegen große Früchte, Einkommen) |
| Schlange | Gift (starkes Gift) | Würgen (Schaden, mehrere Bisse) | Lauern (starke Verlangsamung, Giftwolke) |
| Papagei | Feuerkraft (Schaden, mehr Federn) | Flug (Reichweite, Durchschlag) | Plappern (Tempo, Einkommen) |

Alle Upgrades mit Namen, Preis und Wirkung stehen in `src/upgrades.rs` und im Spiel in der Seitenleiste.

**Upgrade-Effekte:**
- Schaden
- Reichweite
- Tempo
- Flächenschaden
- Durchschlag (ein Geschoss trifft mehrere Früchte)
- Mehrfachschuss
- Verlangsamung
- Gift (Schaden über Zeit)
- Bonusschaden gegen große Früchte (ab Apfel)
- Einkommen pro Welle

## Projektstruktur

```
assets/
├── animals/       Tier-Grafiken (Kenney Animal Pack)
├── audio/         Musik und Sounds (erzeugt mit tools/gen_audio.py)
└── fonts/         Schrift (Fira Sans)
src/
├── main.rs        App-Setup, Spielzustände (Menü, Spiel, Game Over), Neustart
├── view.rs        Kameras, 16:9-Letterbox und UI-Skalierung
├── settings.rs    Einstellungen und Bestwert speichern, Vollbild
├── audio.rs       Musik mit Überblendung, Sounds mit Drosselung und Stimmen-Limit
├── i18n.rs        Übersetzungen (Deutsch/Englisch) für die Menüs
├── title.rs       Lebendige Szene im Hauptmenü
├── fruit_art.rs   Gezeichnete Frucht-Grafiken mit Gesichtern
├── animal_bodies.rs Ganzkörper-Tiere für die Detailansicht (Kenney-Kopf + gezeichneter Körper)
├── config.rs      Werte aller Früchte und Tiere (Balancing)
├── upgrades.rs    Upgrade-Pfade, Pfad-Regeln, effektive Werte
├── map.rs         Weg, Spielfeld- und UI-Bereiche
├── enemy.rs       Früchte spawnen, bewegen, Gift und Verlangsamung
├── tower.rs       Tiere platzieren, auswählen, schießen, Upgrades kaufen, verkaufen
├── projectile.rs  Geschosse, Treffer, Durchschlag, Zerfall der Früchte
├── wave.rs        Wellen, Pausen, Bonus und Einkommen
├── economy.rs     Geld, Leben, Schaden, Game Over
└── ui/
    ├── mod.rs     Schrift, Knöpfe, Hilfsfunktionen
    ├── hud.rs     Herzen, Geld, Wellen-Knopf
    ├── shop.rs    Shop-Leiste mit Tier-Karten
    ├── sidebar.rs Seitenleiste: Tier-Infos, Upgrades, Verkaufen
    ├── menu.rs    Hauptmenü, Credits und Game-Over-Bildschirm
    ├── animals_panel.rs Tier-Übersicht mit Werten, Stärken und Schwächen
    ├── animal_detail.rs Detailansicht eines Tiers mit Bühne und Pfeilen
    ├── settings_panel.rs Einstellungen (Lautstärke, Vollbild, Sprache)
    ├── pause.rs   Pausemenü
    └── fade.rs    Überblendungen zwischen den Bildschirmen
tools/
└── gen_audio.py   Erzeugt alle Sounds und die Musik (Python + numpy)
```

## Audio

Alle Sounds laufen über `src/audio.rs`. Spielcode schickt nur eine Nachricht, z. B. `PlaySfx(Sfx::Place)`.

- **Musik:** ruhiger Menü-Track, schnellerer Spiel-Track. Wechsel mit 1,5 s Überblendung. In der Pause und bei wichtigen Ereignissen (Welle, Boss, Game Over) wird die Musik leiser.
- **Sounds:** jeder Sound hat Mindestabstand, maximale Anzahl gleichzeitig und leichte Zufalls-Tonhöhe. Bei vielen Sounds werden Schüsse und kleine Squishes zuerst weggelassen.
- **Regler:** Gesamt, Musik, Spiel, Menüs. Änderungen wirken sofort und werden gespeichert.
- **Browser:** Ton startet nach dem ersten Klick oder Tastendruck (Skript in `index.html`).
- **Neu erzeugen:** `python3 tools/gen_audio.py` (braucht `numpy`).

**Anpassen:**
- Balancing: `src/config.rs` und `src/upgrades.rs`
- Wellen: `wave_composition` in `src/wave.rs`
- Weg: Wegpunkte in `src/map.rs`

## Credits

- Tier-Grafiken: [Animal Pack](https://kenney.nl/assets/animal-pack) von Kenney (CC0)
- Musik und Sounds: selbst erzeugt mit `tools/gen_audio.py` (CC0, siehe `assets/audio/LICENSE.md`)
- Schrift: [Fira Sans](https://github.com/mozilla/Fira) von Mozilla (SIL Open Font License 1.1)

## Roadmap

- [x] Bevy- und WASM-Setup
- [x] Weg, Früchte, Wellen
- [x] 6 Tiere mit eigenen Fähigkeiten und echten Grafiken
- [x] Zerfall großer Früchte
- [x] Upgrades: 3 Pfade × 5 Stufen pro Tier
- [x] Shop-Leiste, Seitenleiste, Reichweitenanzeige
- [x] Herzen-Anzeige, Schaden abhängig von der Frucht
- [x] Startmenü, Pausen zwischen Wellen, Neustart
- [x] Animiertes Hauptmenü, Einstellungen, Pausemenü, Bestwert
- [x] Grafiken für die Früchte
- [x] Musik (Menü und Spiel) und Sounds
- [ ] Spielstand speichern / Fortsetzen
- [ ] Englische Texte im Spiel (Shop, Upgrades)
- [ ] Balancing der Upgrades
- [ ] Deployment (GitHub Pages / itch.io)
