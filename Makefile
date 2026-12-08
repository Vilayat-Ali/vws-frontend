SHELL := /usr/bin/env bash
.DEFAULT_GOAL := help

.PHONY: help fmt fmt-check lint check test doc deny ci hooks infra-up infra-down infra-logs clean

help: ## Show available targets
	@grep -E '^[a-zA-Z0-9_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

fmt: ## Format all Rust code in the workspace
	cargo fmt --all

fmt-check: ## Check formatting without modifying files
	cargo fmt --all -- --check

lint: ## Run Clippy across all workspace targets with warnings denied
	cargo clippy --workspace --all-targets --all-features -- -D warnings

check: ## Type-check all workspace targets
	cargo check --workspace --all-targets --all-features

test: ## Run all unit, integration, and doc tests
	cargo test --workspace --all-targets --all-features

doc: ## Build workspace documentation with warnings denied
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

deny: ## Run cargo-deny license, advisory, and ban checks
	@command -v cargo-deny >/dev/null 2>&1 || { echo "cargo-deny not installed. Install with: cargo install --locked cargo-deny"; exit 1; }
	cargo deny check

ci: fmt-check lint test doc ## Run the full local CI verification suite

hooks: ## Configure Git to use versioned hooks in .githooks/
	git config --local core.hooksPath .githooks
	chmod +x .githooks/pre-commit

infra-up: ## Start local Postgres, Redis, Kafka, and RabbitMQ services
	docker compose up -d

infra-down: ## Stop local infrastructure services
	docker compose down

infra-logs: ## Tail logs from local infrastructure services
	docker compose logs -f

clean: ## Remove Cargo build artifacts
	cargo clean
