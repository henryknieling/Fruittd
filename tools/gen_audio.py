#!/usr/bin/env python3
"""Generates all sounds and music of Fruittd into assets/audio/.

Everything is synthesized here, so there are no third-party licenses.
Style: playful and organic (marimba, plops, squishes, soft drums).

Usage: python3 tools/gen_audio.py   (needs numpy)
"""

import wave
from pathlib import Path

import numpy as np

SR = 22050
OUT = Path(__file__).resolve().parent.parent / "assets" / "audio"
rng = np.random.default_rng(7)


# ---------------------------------------------------------------- helpers


def t_axis(dur):
    return np.arange(int(dur * SR)) / SR


def note(name):
    """'C4' -> Hz. Sharps as 'C#4'."""
    names = {"C": 0, "C#": 1, "D": 2, "D#": 3, "Eb": 3, "E": 4, "F": 5, "F#": 6,
             "G": 7, "G#": 8, "Ab": 8, "A": 9, "A#": 10, "Bb": 10, "B": 11}
    pitch, octave = name[:-1], int(name[-1])
    midi = 12 * (octave + 1) + names[pitch]
    return 440.0 * 2 ** ((midi - 69) / 12)


def env(n, attack=0.005, decay=0.2):
    t = np.arange(n) / SR
    a = np.clip(t / max(attack, 1e-4), 0, 1)
    return a * np.exp(-np.maximum(t - attack, 0) / decay)


def sweep(f0, f1, dur, curve=1.0):
    t = t_axis(dur)
    x = (t / dur) ** curve
    f = f0 * (f1 / f0) ** x
    return np.sin(2 * np.pi * np.cumsum(f) / SR)


def noise(dur):
    return rng.uniform(-1, 1, int(dur * SR))


def bandpass(x, lo, hi):
    spec = np.fft.rfft(x)
    freqs = np.fft.rfftfreq(len(x), 1 / SR)
    mask = ((freqs >= lo) & (freqs <= hi)).astype(float)
    return np.fft.irfft(spec * mask, len(x))


def marimba(freq, dur=0.6, bright=1.0):
    t = t_axis(dur)
    n = len(t)
    s = np.sin(2 * np.pi * freq * t) * env(n, 0.002, 0.25)
    s += 0.35 * bright * np.sin(2 * np.pi * freq * 3.93 * t) * env(n, 0.001, 0.04)
    s += 0.12 * bright * np.sin(2 * np.pi * freq * 9.2 * t) * env(n, 0.001, 0.015)
    return s


def bell(freq, dur=0.5):
    t = t_axis(dur)
    n = len(t)
    s = np.sin(2 * np.pi * freq * t) * env(n, 0.001, 0.18)
    s += 0.5 * np.sin(2 * np.pi * freq * 2.76 * t) * env(n, 0.001, 0.08)
    s += 0.25 * np.sin(2 * np.pi * freq * 5.4 * t) * env(n, 0.001, 0.04)
    return s


def pluck(freq, dur=0.5):
    t = t_axis(dur)
    n = len(t)
    s = sum(np.sin(2 * np.pi * freq * k * t) / k ** 1.3 * np.exp(-t * (4 + k * 3))
            for k in range(1, 7))
    return s * env(n, 0.003, 10)


def horn(freq, dur=0.5, vibrato=5.0):
    t = t_axis(dur)
    n = len(t)
    f = freq * (1 + 0.006 * np.sin(2 * np.pi * vibrato * t))
    ph = 2 * np.pi * np.cumsum(f) / SR
    s = sum(np.sin(ph * k) / k ** 1.6 for k in range(1, 8))
    a = np.clip(t / 0.04, 0, 1) * np.clip((dur - t) / 0.08, 0, 1)
    return s * a


def pad(freqs, dur):
    t = t_axis(dur)
    s = np.zeros(len(t))
    for f in freqs:
        for detune in (0.997, 1.003):
            s += np.sin(2 * np.pi * f * detune * t) + 0.2 * np.sin(4 * np.pi * f * detune * t)
    a = np.clip(t / 0.6, 0, 1) * np.clip((dur - t) / 0.6, 0, 1)
    return s * a / (len(freqs) * 2)


def kick(dur=0.3):
    return sweep(140, 45, dur, 0.4) * env(int(dur * SR), 0.001, 0.12)


def snare(dur=0.18):
    n = int(dur * SR)
    return (bandpass(noise(dur), 900, 6000) * env(n, 0.001, 0.05)
            + 0.4 * sweep(220, 160, dur) * env(n, 0.001, 0.04))


def shaker(dur=0.06):
    return bandpass(noise(dur), 5000, 10000) * env(int(dur * SR), 0.004, 0.015)


def mix(*parts):
    """parts: (signal, start_seconds, gain)."""
    end = max(int(start * SR) + len(sig) for sig, start, _ in parts)
    out = np.zeros(end)
    for sig, start, gain in parts:
        i = int(start * SR)
        out[i:i + len(sig)] += sig * gain
    return out


def finish(x, peak=0.9, fade_ms=4):
    x = x - np.mean(x)
    f = int(fade_ms / 1000 * SR)
    if f and len(x) > 2 * f:
        x[-f:] *= np.linspace(1, 0, f)
    m = np.max(np.abs(x)) or 1.0
    return x / m * peak


def write(path, x):
    path = OUT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    data = (np.clip(x, -1, 1) * 32767).astype("<i2")
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(data.tobytes())


# ---------------------------------------------------------------- UI


def ui_sounds():
    for i, f in enumerate([1.0, 1.07, 0.94]):
        d = 0.05
        s = sweep(950 * f, 420 * f, d, 0.5) * env(int(d * SR), 0.001, 0.014)
        write(f"ui/click_{i}.wav", finish(s, 0.8))

    d = 0.025
    write("ui/hover.wav", finish(sweep(2200, 1800, d) * env(int(d * SR), 0.001, 0.006), 0.5))

    write("ui/open.wav", finish(mix((marimba(note("C6"), 0.3), 0, 0.8),
                                     (marimba(note("G6"), 0.35), 0.06, 1.0)), 0.7))
    write("ui/close.wav", finish(mix((marimba(note("G5"), 0.3), 0, 1.0),
                                      (marimba(note("C5"), 0.35), 0.06, 0.8)), 0.7))

    d = 0.22
    t = t_axis(d)
    buzz = np.sign(np.sin(2 * np.pi * np.where(t < 0.09, 210, 160) * t))
    write("ui/denied.wav", finish(bandpass(buzz, 60, 1400) * env(len(t), 0.003, 0.07), 0.6))

    write("ui/start.wav", finish(mix(*[(marimba(note(n), 0.5), i * 0.07, 1.0)
                                        for i, n in enumerate(["C5", "E5", "G5", "C6"])],
                                      (bell(note("C7"), 0.6), 0.28, 0.4)), 0.8))

    d = 0.07
    write("ui/select.wav", finish(sweep(520, 1100, d, 0.7) * env(int(d * SR), 0.002, 0.025), 0.7))


# ---------------------------------------------------------------- gameplay


def gameplay_sounds():
    d = 0.25
    thump = sweep(190, 70, d, 0.4) * env(int(d * SR), 0.001, 0.06)
    knock = bandpass(noise(0.08), 200, 2500) * env(int(0.08 * SR), 0.001, 0.015)
    write("game/place.wav", finish(mix((thump, 0, 1.0), (knock, 0, 0.6),
                                        (marimba(note("G5"), 0.3), 0.03, 0.35)), 0.85))

    write("game/upgrade.wav", finish(mix(*[(bell(note(n), 0.5), i * 0.06, 1.0)
                                            for i, n in enumerate(["E5", "G#5", "B5", "E6"])]), 0.75))

    coins = [(bell(f, 0.35), t0, g) for f, t0, g in
             [(2100, 0, 1.0), (2600, 0.07, 0.8), (2350, 0.13, 0.7), (2900, 0.2, 0.5)]]
    write("game/sell.wav", finish(mix(*coins), 0.6))

    # Squishes: a dropping "bloop" plus wet noise. Bigger fruit = lower.
    for size, (f0, f1, d) in {"small": (750, 260, 0.12), "medium": (480, 150, 0.18),
                              "large": (300, 70, 0.3)}.items():
        for v in range(2):
            k = 1 + (v - 0.5) * 0.12
            n = int(d * SR)
            bloop = sweep(f0 * k, f1 * k, d, 0.6) * env(n, 0.002, d / 3)
            wet = bandpass(noise(d), 300, 3000) * env(n, 0.001, d / 5)
            wet *= 0.6 + 0.4 * np.sin(2 * np.pi * 45 * t_axis(d))
            write(f"game/squish_{size}_{v}.wav", finish(bloop + 0.5 * wet, 0.85))

    d = 0.45
    t = t_axis(d)
    f = np.linspace(420, 110, len(t)) * (1 + 0.08 * np.sin(2 * np.pi * 18 * t))
    boing = np.sin(2 * np.pi * np.cumsum(f) / SR) * env(len(t), 0.003, 0.18)
    write("game/life_lost.wav", finish(mix((boing, 0, 1.0), (kick(), 0, 0.7)), 0.85))

    # Tower attacks.
    d = 0.1
    fwip = bandpass(noise(d), 600, 3200) * env(int(d * SR), 0.01, 0.03)
    write("towers/monkey.wav", finish(fwip, 0.7))

    write("towers/hippo.wav", finish(mix((kick(0.25), 0, 1.0),
                                          (bandpass(noise(0.1), 80, 600) * env(int(0.1 * SR), 0.001, 0.03), 0, 0.5)), 0.85))

    d = 0.09
    write("towers/giraffe.wav", finish(mix((sweep(560, 300, d) * env(int(d * SR), 0.002, 0.03), 0, 1.0),
                                            (bandpass(noise(0.04), 1500, 6000) * env(int(0.04 * SR), 0.001, 0.01), 0, 0.5)), 0.7))

    write("towers/elephant.wav", finish(mix((horn(note("A4"), 0.28), 0, 1.0),
                                             (horn(note("E5"), 0.22), 0.08, 0.6)), 0.6))

    d = 0.22
    hiss = bandpass(noise(d), 4000, 10000) * np.clip(t_axis(d) / 0.04, 0, 1) * env(int(d * SR), 0.001, 0.08)
    write("towers/snake.wav", finish(hiss, 0.55))

    d = 0.035
    write("towers/parrot.wav", finish(sweep(2600, 3400, d) * env(int(d * SR), 0.001, 0.01), 0.5))


# ---------------------------------------------------------------- events


def event_sounds():
    write("events/wave_start.wav", finish(mix((horn(note("G4"), 0.22), 0, 1.0),
                                               (horn(note("C5"), 0.5), 0.2, 1.0),
                                               (kick(), 0, 0.6), (kick(), 0.2, 0.7),
                                               (snare(), 0.2, 0.3)), 0.8))

    write("events/wave_clear.wav", finish(mix(*[(marimba(note(n), 0.6), i * 0.09, 1.0)
                                                 for i, n in enumerate(["C5", "E5", "G5", "C6", "E6"])],
                                               (bell(2400, 0.4), 0.4, 0.3),
                                               (bell(2900, 0.4), 0.48, 0.25)), 0.8))

    parts = [(kick(0.35), i * 0.14, 0.6 + i * 0.08) for i in range(5)]
    parts += [(horn(note("A2"), 0.9, 3), 0.55, 1.0), (horn(note("C3"), 0.9, 3), 0.55, 0.6),
              (horn(note("E3"), 0.9, 3), 0.55, 0.4)]
    write("events/boss.wav", finish(mix(*parts), 0.85))

    seq = [("G4", 0.0), ("F4", 0.28), ("Eb4", 0.56), ("D4", 0.84)]
    parts = [(marimba(note(n), 0.8), t0, 1.0) for n, t0 in seq]
    parts += [(pad([note("C3"), note("Eb3"), note("G3")], 1.6), 1.05, 0.7),
              (marimba(note("C4"), 1.2), 1.12, 1.0)]
    write("events/game_over.wav", finish(mix(*parts), 0.8))


# ---------------------------------------------------------------- music


def loop(parts, length):
    """Mixes parts and wraps everything outside [0, length) around (seamless loop)."""
    pre = SR
    out = np.zeros(pre + int(length * SR) + SR * 4)
    for sig, start, gain in parts:
        i = pre + int(start * SR)
        out[i:i + len(sig)] += sig * gain
    n = int(length * SR)
    body = out[pre:pre + n].copy()
    tail = out[pre + n:]
    body[:len(tail)] += tail[:n]
    body[n - pre:] += out[:pre]
    return body


CHORDS = {
    "C": ["C", "E", "G"], "Am": ["A", "C", "E"], "F": ["F", "A", "C"], "G": ["G", "B", "D"],
    "Dm": ["D", "F", "A"], "Em": ["E", "G", "B"],
}


def menu_music():
    bpm = 84
    beat = 60 / bpm
    prog = ["C", "Am", "F", "G", "C", "Em", "F", "G"]
    bar = beat * 4
    parts = []
    melody_rng = np.random.default_rng(3)
    scale = ["C5", "D5", "E5", "G5", "A5", "C6"]
    for rep in range(2):
        for b, chord in enumerate(prog):
            t0 = (rep * len(prog) + b) * bar
            tones = CHORDS[chord]
            parts.append((pad([note(n + "3") for n in tones], bar + 0.8), t0 - 0.2, 0.55))
            parts.append((pluck(note(tones[0] + "2"), bar), t0, 0.7))
            pattern = [tones[0] + "4", tones[1] + "4", tones[2] + "4", tones[1] + "4"] * 2
            for i, n in enumerate(pattern):
                parts.append((marimba(note(n), 0.6, 0.6), t0 + i * beat / 2, 0.28))
            for i in range(8):
                parts.append((shaker(), t0 + i * beat / 2 + beat / 4, 0.05 + 0.03 * (i % 2)))
            if rep == 1 or b % 2 == 1:
                for k in range(3):
                    if melody_rng.random() < 0.6:
                        n = scale[melody_rng.integers(len(scale))]
                        parts.append((bell(note(n), 0.9), t0 + k * beat * 1.333, 0.22))
    length = 2 * len(prog) * bar
    write("music/menu.wav", finish(loop(parts, length), 0.7, 0))


def game_music():
    bpm = 116
    beat = 60 / bpm
    bar = beat * 4
    prog = ["Am", "F", "C", "G", "Am", "F", "Dm", "G"]
    parts = []
    melody_rng = np.random.default_rng(11)
    scale = ["A4", "C5", "D5", "E5", "G5", "A5"]
    for rep in range(2):
        for b, chord in enumerate(prog):
            t0 = (rep * len(prog) + b) * bar
            tones = CHORDS[chord]
            root = note(tones[0] + "2")
            for i in range(8):
                f = root * (2 if i in (3, 7) else 1)
                parts.append((pluck(f, beat / 2 + 0.1), t0 + i * beat / 2, 0.55))
            for i in (0, 2):
                parts.append((kick(), t0 + i * beat, 0.7))
            if rep == 1 or b >= 4:
                parts.append((kick(), t0 + 2.5 * beat, 0.45))
            for i in (1, 3):
                parts.append((snare(), t0 + i * beat, 0.32))
            for i in range(8):
                parts.append((shaker(), t0 + i * beat / 2, 0.08 + 0.06 * (i % 2)))
            for i, n in enumerate([tones[0], tones[2], tones[1], tones[2]]):
                parts.append((pluck(note(n + "4"), 0.3), t0 + (i * 2 + 1) * beat / 2, 0.16))
            # Syncopated marimba melody, denser in the second half.
            slots = [0, 0.75, 1.5, 2, 2.75, 3.5]
            for s in slots:
                if melody_rng.random() < (0.5 if rep == 0 else 0.75):
                    n = scale[melody_rng.integers(len(scale))]
                    parts.append((marimba(note(n), 0.5), t0 + s * beat, 0.3))
    length = 2 * len(prog) * bar
    write("music/game.wav", finish(loop(parts, length), 0.7, 0))


if __name__ == "__main__":
    ui_sounds()
    gameplay_sounds()
    event_sounds()
    menu_music()
    game_music()
    print("written to", OUT)
