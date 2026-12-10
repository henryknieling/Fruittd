# Fruittd 🍇🦁

Ein Tower-Defense-Spiel in Rust mit [Bevy](https://bevyengine.org/) 0.20, spielbar im Browser (WebAssembly) und auf dem Desktop.

Früchte rollen über den Weg, deine Tiere halten sie auf. Jede Frucht, die das Ende erreicht, kostet ein Leben.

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
trunk serve --open   # Browser
cargo run            # Desktop
trunk build --release  # Release-Build nach dist/
```

## Spielen

- `1`–`6`: Tier auswählen (die Auswahl ist im HUD mit `>` markiert)
- Linksklick: Tier platzieren. Nicht auf dem Weg und nicht auf einem anderen Tier.

Du startest mit **150$** und **20 Leben**. Jede besiegte Frucht bringt Geld. Nach jeder Welle gibt es eine kurze Pause, dann kommt die nächste, größere Welle. Bei 0 Leben ist das Spiel vorbei.

## Früchte (Gegner)

Größere Früchte sind zäher und zerfallen beim Tod in kleinere.

| Frucht | Leben | Tempo | Belohnung | Zerfällt in |
|---|---|---|---|---|
| Weintraube | 3 | 110 | 2$ | – |
| Erdbeere | 6 | 95 | 3$ | 1× Weintraube |
| Banane | 10 | 125 | 4$ | 1× Erdbeere |
| Apfel | 18 | 80 | 5$ | 2× Banane |
| Ananas | 35 | 65 | 8$ | 2× Apfel |
| Wassermelone | 120 | 40 | 25$ | 3× Ananas |

Neue Früchte kommen in diesen Wellen dazu:

| Frucht | ab Welle |
|---|---|
| Erdbeere | 2 |
| Banane | 4 |
| Apfel | 6 |
| Ananas | 8 |
| Wassermelone (Boss) | jede 10. Welle |

## Tiere (Türme)

| Taste | Tier | Kosten | Schaden | Reichweite | Schussabstand | Besonderheit |
|---|---|---|---|---|---|---|
| 1 | Affe | 40$ | 1 | 130 | 0,6 s | günstiger Allrounder |
| 2 | Löwe | 100$ | 6 | 100 | 1,0 s | sehr stark, kurze Reichweite |
| 3 | Giraffe | 80$ | 2 | 300 | 1,2 s | riesige Reichweite |
| 4 | Elefant | 120$ | 3 | 120 | 1,8 s | Flächenschaden (Radius 60) |
| 5 | Schildkröte | 60$ | 0,5 | 120 | 0,9 s | verlangsamt um 50 % für 2 s |
| 6 | Papagei | 70$ | 0,7 | 140 | 0,2 s | sehr schnelle Schüsse |

Jedes Tier zielt auf die Frucht in Reichweite, die am weitesten gekommen ist.

## Projektstruktur

```
src/
├── main.rs        App-Setup, Spielzustände, Plugins
├── config.rs      Werte aller Früchte und Tiere (Balancing)
├── map.rs         Weg (Wegpunkte) und Kartendarstellung
├── enemy.rs       Früchte spawnen und bewegen
├── tower.rs       Tiere auswählen, platzieren, schießen
├── projectile.rs  Geschosse, Treffer, Zerfall der Früchte
├── wave.rs        Wellen und deren Zusammensetzung
├── economy.rs     Geld, Leben, Game Over
└── ui.rs          HUD und Game-Over-Anzeige
```

**Anpassen:**
- Balancing: `src/config.rs`
- Wellen: `wave_composition` in `src/wave.rs`
- Weg: Wegpunkte in `src/map.rs`

## Roadmap

- [x] Bevy- und WASM-Setup
- [x] Weg, Früchte, Wellen
- [x] 6 Tiere mit eigenen Fähigkeiten
- [x] Zerfall großer Früchte
- [ ] Echte Grafiken statt Platzhalter
- [ ] Reichweite beim Platzieren anzeigen
- [ ] Upgrades für Tiere
- [ ] Neustart nach Game Over
- [ ] Sound
- [ ] Deployment (GitHub Pages / itch.io)
