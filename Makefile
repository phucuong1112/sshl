.PHONY: all build build-release check test test-unit test-integration test-one \
        lint fmt fmt-check clean bench doc install uninstall run run-release run-no-health \
        config-show config-export config-validate config-edit watch coverage audit fix help

# ─── Config ───────────────────────────────────────────────────────────────────
BINARY      := sshl
CARGO       := cargo
TARGET_DIR  := target
RELEASE_BIN := $(TARGET_DIR)/release/$(BINARY)
DEBUG_BIN   := $(TARGET_DIR)/debug/$(BINARY)

# Pass TEST= to run a single test, e.g.: make test-one TEST=fuzzy_search
TEST        ?=
# Pass THEME= to launch with a theme, e.g.: make run THEME=gruvbox
THEME       ?=

# ─── Default ──────────────────────────────────────────────────────────────────
all: fmt-check lint test build  ## Run fmt-check, lint, test, and build (CI-equivalent)

# ─── Build ────────────────────────────────────────────────────────────────────
build:  ## Build debug binary
	$(CARGO) build --all-features

build-release:  ## Build optimised release binary
	$(CARGO) build --release --all-features

check:  ## Fast compile check without producing a binary
	$(CARGO) check --all-features

# ─── Test ─────────────────────────────────────────────────────────────────────
test:  ## Run all tests (unit + integration)
	$(CARGO) test --all-features

test-unit:  ## Run unit tests only (src/lib.rs targets)
	$(CARGO) test --all-features --lib

test-integration:  ## Run integration tests only (tests/ directory)
	$(CARGO) test --all-features --test '*'

test-one:  ## Run a single test by name  (make test-one TEST=<pattern>)
	$(CARGO) test --all-features -- $(TEST)

test-verbose:  ## Run all tests with stdout shown
	$(CARGO) test --all-features -- --nocapture

# ─── Lint & Format ────────────────────────────────────────────────────────────
lint:  ## Run clippy with -D warnings (matches CI)
	$(CARGO) clippy --all-features -- -D warnings

lint-fix:  ## Auto-fix clippy suggestions
	$(CARGO) clippy --all-features --fix --allow-dirty

fmt:  ## Auto-format all source files
	$(CARGO) fmt --all

fmt-check:  ## Check formatting without modifying files (matches CI)
	$(CARGO) fmt --all -- --check

fix:  ## Run fmt + lint-fix in one shot
	$(CARGO) fmt --all
	$(CARGO) clippy --all-features --fix --allow-dirty

# ─── Run ──────────────────────────────────────────────────────────────────────
run:  ## Launch TUI  (make run THEME=gruvbox to use a theme)
	$(CARGO) run -- $(if $(THEME),--theme $(THEME),)

run-test:  ## Launch TUI for testing
	$(CARGO) run -- $(if $(THEME),--theme $(THEME),) --ssh-config ./examples/sample_ssh_config

run-release:  ## Launch release TUI
	$(CARGO) run --release -- $(if $(THEME),--theme $(THEME),)

run-no-health:  ## Launch TUI with health checks disabled
	$(CARGO) run -- --no-health-check

config-show:  ## Show current resolved configuration
	$(CARGO) run -- config show

config-export:  ## Write resolved config to ~/.config/sshl/config.toml
	@mkdir -p ~/.config/sshl
	$(CARGO) run -- config show > ~/.config/sshl/config.toml
	@echo "Config written to ~/.config/sshl/config.toml"

config-validate:  ## Validate configuration file
	$(CARGO) run -- config validate

db-stats:  ## Show SQLite database statistics
	$(CARGO) run -- db stats

db-clear-history:  ## Clear connection history from the database
	$(CARGO) run -- db clear-history

db-vacuum:  ## Vacuum the SQLite database
	$(CARGO) run -- db vacuum

# ─── Benchmarks ───────────────────────────────────────────────────────────────
bench:  ## Run all Criterion benchmarks
	$(CARGO) bench

bench-config:  ## Run only the config-parsing benchmark
	$(CARGO) bench --bench config_parsing

bench-fuzzy:  ## Run only the fuzzy-search benchmark
	$(CARGO) bench --bench fuzzy_search

# ─── Documentation ────────────────────────────────────────────────────────────
doc:  ## Build and open rustdoc in the browser
	$(CARGO) doc --all-features --no-deps --open

doc-build:  ## Build rustdoc without opening
	$(CARGO) doc --all-features --no-deps

# ─── Quality & Security ───────────────────────────────────────────────────────
audit:  ## Audit dependencies for known vulnerabilities (requires cargo-audit)
	@command -v cargo-audit >/dev/null 2>&1 \
		|| (echo "Installing cargo-audit..." && $(CARGO) install cargo-audit)
	$(CARGO) audit

coverage:  ## Generate test coverage report (requires cargo-tarpaulin, Linux/macOS)
	@command -v cargo-tarpaulin >/dev/null 2>&1 \
		|| (echo "Installing cargo-tarpaulin..." && $(CARGO) install cargo-tarpaulin)
	$(CARGO) tarpaulin --all-features --out Html --output-dir $(TARGET_DIR)/coverage
	@echo "Coverage report: $(TARGET_DIR)/coverage/tarpaulin-report.html"

# ─── Install / Clean ──────────────────────────────────────────────────────────
install:  ## Install release binary to ~/.cargo/bin
	$(CARGO) install --path .

uninstall:  ## Uninstall binary from ~/.cargo/bin
	$(CARGO) uninstall $(BINARY)

clean:  ## Remove all build artefacts
	$(CARGO) clean

# ─── CI simulation ────────────────────────────────────────────────────────────
ci: fmt-check lint test build  ## Simulate the full CI pipeline locally

# ─── Help ─────────────────────────────────────────────────────────────────────
help:  ## Show this help
	@awk 'BEGIN {FS = ":.*##"; printf "\nUsage:\n  make \033[36m<target>\033[0m\n\nTargets:\n"} \
	     /^[a-zA-Z_-]+:.*?##/ { printf "  \033[36m%-20s\033[0m %s\n", $$1, $$2 }' $(MAKEFILE_LIST)
