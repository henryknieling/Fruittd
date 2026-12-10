# Startet das Spiel im Browser (führt vorher format, check und test aus)
run: format check test
    trunk serve --open

# Code formatieren
format:
    cargo fmt

# Kompilieren prüfen und Lints ausführen
check:
    cargo check
    cargo clippy -- -D warnings

# Tests ausführen
test:
    cargo test
