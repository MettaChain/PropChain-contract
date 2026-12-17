.PHONY: help build build-wasm test fmt fmt-check clippy audit check clean

CARGO ?= cargo
STELLAR ?= stellar

help: ## Show available workspace commands
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

build: ## Build all workspace crates
	$(CARGO) build --workspace

build-wasm: ## Build optimized Soroban Wasm artifacts
	$(CARGO) build --workspace --target wasm32-unknown-unknown --release

test: ## Run all workspace unit and integration tests
	$(CARGO) test --workspace

fmt: ## Format Rust code across the workspace
	$(CARGO) fmt --all

fmt-check: ## Check formatting without modifying files (CI-friendly)
	$(CARGO) fmt --all -- --check

clippy: ## Run Clippy lints across all targets and fail on warnings
	$(CARGO) clippy --workspace --all-targets -- -D warnings

audit: ## Run dependency security advisory scan (requires cargo-audit)
	$(CARGO) audit

check: fmt-check clippy test ## Run formatting check, Clippy, and tests

clean: ## Remove build artifacts
	$(CARGO) clean
