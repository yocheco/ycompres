.DEFAULT_GOAL := help
.PHONY: help install uninstall test release

BIN_DIR ?= $(HOME)/.local/bin

help: ## Muestra esta ayuda
	@awk -F ':.*## ' '/^[a-z-]+:.*## / { printf "  make %-10s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

install: ## Compila e instala ycompres en ~/.local/bin, sin publicar
	@YCOMPRES_BIN_DIR="$(BIN_DIR)" ./scripts/install-local.sh

uninstall: ## Borra ycompres de ~/.local/bin
	rm -f "$(BIN_DIR)/ycompres"

test: ## Revisa el formato, Clippy y las pruebas
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test

release: ## Compila el ejecutable estático en dist/ (necesita Docker)
	./scripts/build-release.sh
