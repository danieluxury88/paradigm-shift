# Paradigm Shift: common tasks. Run `make help` for the list.
SHELL := /bin/bash
export PATH := $(HOME)/.cargo/bin:$(PATH)

ZIP := build/paradigm-shift-web.zip
# The submission build has its own Cargo target and output folders, so it can
# run while `make serve` keeps the preview on port 4173 (Trunk's server owns
# `dist/` and `target/wasm32-unknown-unknown`).
WEB_DIST := build/web
WEB_TARGET := target/web
# Replace absolute local paths (home folder, crate registry, toolchain) in
# panic messages with neutral names, so the published wasm names no one's
# machine. `make web` checks that none is left.
WEB_RUSTFLAGS := --remap-path-prefix=$(CURDIR)=paradigm-shift --remap-path-prefix=$(HOME)/.cargo=cargo --remap-path-prefix=$(HOME)/.rustup=rustup

.PHONY: help run brp test check web serve itch clean

help: ## List the available targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-8s %s\n", $$1, $$2}'

run: ## Play natively in a window (fast incremental builds)
	cargo run --features dev

brp: ## Play natively with remote control for coding agents (BRP on 127.0.0.1:15702)
	cargo run --features dev,brp

test: ## Run the unit tests (level files are validated here)
	cargo test --features dev

check: ## Format check, lints and tests
	cargo fmt --check
	cargo clippy --features dev --all-targets -- -D warnings
	cargo test --features dev

serve: ## Play the optimized web build locally with live reload (http://localhost:4173)
	trunk serve --release --address 0.0.0.0 --port 4173

web: ## Build the optimized web version and zip it for itch.io (set SHARE_URL to the game's page)
	CARGO_TARGET_DIR=$(WEB_TARGET) RUSTFLAGS="$(WEB_RUSTFLAGS)" trunk build --release --public-url ./ --dist $(WEB_DIST)
	@if grep -q "$(HOME)" $(WEB_DIST)/*.wasm $(WEB_DIST)/*.js; then echo "error: absolute local paths left in the web build"; exit 1; fi
	@mkdir -p build && rm -f $(ZIP)
	cd $(WEB_DIST) && zip -qr ../../$(ZIP) . -x '.stage/*' '.trunk-lock'
	@echo "Upload $(ZIP) to itch.io as an HTML game (\"This file will be played in the browser\")."
	@du -h $(ZIP)

clean: ## Remove build output
	cargo clean
	rm -rf dist build
