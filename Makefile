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

.PHONY: help run brp test check web serve itch deploy clean

# Our own server: the same build as itch.io, served at its own subdomain.
DEPLOY_HOST := vps-daniel
DEPLOY_DIR := /var/www/sites/paradigm-shift/public
DEPLOY_URL := https://paradigm-shift.seriousdesign.net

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
	cp favicon.svg llms.txt feedback.php $(WEB_DIST)/
	@mkdir -p build && rm -f $(ZIP)
	cd $(WEB_DIST) && zip -qr ../../$(ZIP) . -x '.stage/*' '.trunk-lock' 'feedback.php'
	@echo "Upload $(ZIP) to itch.io as an HTML game (\"This file will be played in the browser\")."
	@du -h $(ZIP)

deploy: ## Upload the last `make web` build to the server (build with SHARE_URL=https://paradigm-shift.seriousdesign.net)
	@test -f $(WEB_DIST)/index.html || { echo "error: run make web first"; exit 1; }
	ssh $(DEPLOY_HOST) 'cp -a $(DEPLOY_DIR) $(DEPLOY_DIR).previous.new && rm -rf $(DEPLOY_DIR).previous && mv $(DEPLOY_DIR).previous.new $(DEPLOY_DIR).previous'
	ssh $(DEPLOY_HOST) 'mkdir -p /var/www/sites/paradigm-shift/var/feedback && chgrp webdev /var/www/sites/paradigm-shift/var /var/www/sites/paradigm-shift/var/feedback && chmod 2775 /var/www/sites/paradigm-shift/var /var/www/sites/paradigm-shift/var/feedback'
	rsync -rlptz --no-owner --no-group --chmod=D2755,F644 --exclude '.trunk-lock' --exclude '.stage' --delete $(WEB_DIST)/ $(DEPLOY_HOST):$(DEPLOY_DIR)/
	@echo "Deployed to $(DEPLOY_URL) (the previous version is in $(DEPLOY_DIR).previous)."

clean: ## Remove build output
	cargo clean
	rm -rf dist build
