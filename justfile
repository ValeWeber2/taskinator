# Default recipe
default:
    @just --list

# Build
install:
    cargo install --path . --root "$HOME/.local" --force
