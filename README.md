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
| Linksklick auf ein Tier | Tierwerte und Verkauf in der Seitenleiste anzeigen |
| Linksklick auf einen Haufen | Geld einsammeln |
| `Leertaste` | nächste Welle starten |
| `Esc` / Rechtsklick | Auswahl abbrechen |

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
| 1 | Affe | 40$ | 1 | 130 | 1,7 | Nusswurf und Schwanzgriff auf Trauben |
| 2 | Nilpferd | 100$ | 3 + 3 + 6 | 100 | 0,5 Kombos | zwei Einzelbisse, dann ein markierter Flächenbiss (Radius 42) |
| 3 | Giraffe | 80$ | 3 / 1 | 92 / 245 | 0,42 / 1,11 | Halsschwung im Fächer / Zunge zieht entfernte Früchte auf den nächsten Punkt ihrer bereits gelaufenen Strecke im Schlagradius |
| 4 | Elefant | 120$ | 3 / 4 | 110 / 65 | 0,56 / 0,91 | markierter Stampfer (Radius 72), Stoßzähne und Rüsselgriff bis 94 |
| 5 | Schlange | 60$ | 0,5 | 105 | 1,1 | Giftbiss und Würgegriff bis zur nächsten Fruchtschicht |
| 6 | Papagei | 70$ | 1,5 | 140 | bis zu 1,5 | Flügelschlag (Radius 24) und ein Nest für kleine Früchte |

Bei der Zielwahl zählt meist, wie weit eine Frucht auf dem Weg gekommen ist. Beim Verkaufen gibt es 70 % des insgesamt ausgegebenen Geldes zurück.

Nilpferde können auch auf Wasserflächen platziert werden. Karten definieren diese Flächen in `WaterAreas`.

Der Elefant greift mit dem Rüssel parallel zu seinen Angriffen. Größere Früchte brauchen länger, bis er sie aufgefressen hat, und schrumpfen dabei sichtbar.

Der Affe fängt nur Trauben mit dem Schwanz. Er knabbert 3 Sekunden an der Traube, während sie kontinuierlich schrumpft.

Die Schlange markiert vergiftete Früchte grün und zeigt den laufenden Giftschaden an. Ihr Würgegriff hält eine Frucht auf dem Weg fest, bis ihre aktuelle Schicht aufbricht. Die kleineren Früchte laufen anschließend weiter.

Der Papagei kreist um sein Nest und schlägt im Anflug mit den Flügeln zu. Er holt jeweils eine Traube oder Erdbeere ins Nest und frisst sie, sobald sein Revier frei ist. Vom Aufheben bis zum Fressen ist die Frucht vor anderen Türmen geschützt.

## Futter und Haufen

Vollständig gefressene Früchte füllen den Futterzähler eines Tieres. Trauben zählen als 1 Punkt, Erdbeeren als 2, Bananen als 3, Äpfel als 4, Ananas als 6 und Wassermelonen als 8. In der Seitenleiste siehst du den Fortschritt des ausgewählten Tieres.

| Tier | Futterpunkte pro Haufen |
|---|---:|
| Papagei | 2 |
| Affe | 3 |
| Giraffe | 4 |
| Elefant | 5 |
| Nilpferd | 7 |

Das Tier hebt kurz das Hinterteil und der Haufen landet hinter ihm. Die größte Frucht im Haufen bestimmt Farbe und Form. Beim Einsammeln erhältst du die normale Belohnung der gefressenen Früchte plus 1$ je Frucht. Abschüsse und Wellenboni zahlen wie gewohnt direkt aus.

## Projektstruktur

```
assets/
├── animals/       Tier-Grafiken (Kenney Animal Pack)
└── fonts/         Schrift (Fira Sans)
src/
├── main.rs        App-Setup, Spielzustände (Menü, Spiel, Game Over), Neustart
├── config.rs      Werte aller Früchte und Tiere (Balancing)
├── giraffe.rs     Zungenzug und Halsschwung
├── hippo.rs       Bissfolge und Flächenangriff
├── elephant.rs    Stampfen, Stoßzähne und Rüsselgriff
├── map.rs         Weg, Spielfeld- und UI-Bereiche
├── monkey.rs      Nusswurf und Wurfbewegung
├── parrot.rs      Patrouille, Flügelschlag und Nest
├── snake.rs       Giftbiss und Würgegriff
├── enemy.rs       Früchte spawnen, bewegen, Gift und Verlangsamung
├── tower.rs       Tiere platzieren, auswählen und verkaufen
├── projectile.rs  Geschosse, Treffer, Durchschlag, Zerfall der Früchte
├── wave.rs        Wellen, Pausen, Bonus und Einkommen
├── economy.rs     Geld, Leben, Schaden, Game Over
└── ui/
    ├── mod.rs     Schrift, Knöpfe, Hilfsfunktionen
    ├── hud.rs     Herzen, Geld, Wellen-Knopf
    ├── shop.rs    Shop-Leiste mit Tier-Karten
    ├── sidebar.rs Seitenleiste: Tier-Infos und Verkaufen
    └── menu.rs    Hauptmenü und Game-Over-Bildschirm
```

**Anpassen:**
- Balancing: `src/config.rs`
- Wellen: `wave_composition` in `src/wave.rs`
- Weg: Wegpunkte in `src/map.rs`

## Credits

- Tier-Grafiken: [Animal Pack](https://kenney.nl/assets/animal-pack) von Kenney (CC0)
- Schrift: [Fira Sans](https://github.com/mozilla/Fira) von Mozilla (SIL Open Font License 1.1)

## Roadmap

- [x] Bevy- und WASM-Setup
- [x] Weg, Früchte, Wellen
- [x] 6 Tiere mit eigenen Fähigkeiten und echten Grafiken
- [x] Zerfall großer Früchte
- [x] Shop-Leiste, Seitenleiste, Reichweitenanzeige
- [x] Herzen-Anzeige, Schaden abhängig von der Frucht
- [x] Startmenü, Pausen zwischen Wellen, Neustart
- [ ] Grafiken für die Früchte
- [ ] Sound
- [ ] Neue Upgrades für die Tiere
- [ ] Deployment (GitHub Pages / itch.io)
