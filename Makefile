SHELL := /bin/bash
.DEFAULT_GOAL := help
.PHONY: help setup install-rust dev-up dev-down dev-logs migrate dev-api dev-web lint test check check-local fmt e2e acceptance audit
help:
	@echo 'make setup         Create local config with random secrets'
	@echo 'make dev-up        Build and start Docker hot reload stack'
	@echo 'make dev-down      Stop stack, preserving database'
	@echo 'make dev-logs      Follow development logs'
	@echo 'make migrate       Apply SQLite migrations in Docker'
	@echo 'make check         Run lint, tests and build in Docker'
	@echo 'make check-local   Run the same checks using host tools'
	@echo 'make e2e           Browser tests against an isolated database (host tools)'
	@echo 'make acceptance    Validate all 11 steps against an isolated API (host tools)'
	@echo 'make audit         Dependency advisory checks (host tools)'
setup:
	python3 scripts/setup.py
install-rust:
	bash scripts/install-rust.sh
dev-up: setup
	docker compose up --build -d --wait --wait-timeout 1200
dev-down:
	docker compose down
dev-logs:
	docker compose logs -f --tail=50
migrate: setup
	docker compose run --build --rm --no-deps api cargo run --locked -- migrate
dev-api: setup
	cargo run --locked --manifest-path backend/Cargo.toml
dev-web:
	npm --prefix frontend run dev
lint: setup
	docker compose run --build --rm --no-deps api cargo fmt --all -- --check
	docker compose run --rm --no-deps api cargo clippy --locked --all-targets -- -D warnings
	docker compose run --rm --no-deps web sh -c 'npm ci --no-fund && npm run format:check && npm run lint && npm run typecheck'
test: setup
	docker compose run --build --rm --no-deps api cargo test --locked
	docker compose run --rm --no-deps web sh -c 'npm ci --no-fund && npm test && npm run build'
check: lint test
check-local:
	bash scripts/check.sh
fmt:
	cargo fmt --manifest-path backend/Cargo.toml
	npm --prefix frontend run format
e2e:
	cd frontend && npx playwright test
acceptance:
	bash scripts/acceptance.sh
audit:
	cargo audit --file backend/Cargo.lock
	npm --prefix frontend audit --audit-level=high
