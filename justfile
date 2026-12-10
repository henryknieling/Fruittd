# Starts the game in the browser (runs format, check and test first)
run: format check test
    trunk serve --open

# Format the code
format:
    cargo fmt

# Type-check and run lints
check:
    cargo check
    cargo clippy -- -D warnings

# Run the tests
test:
    cargo test
