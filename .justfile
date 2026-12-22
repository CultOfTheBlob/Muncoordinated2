default: watch

watch:
  @cargo leptos watch

fmt:
  @cargo fmt

lint: fmt
  @cargo clippy -- -D warnings

test: lint
  @cargo test

build: test
  @cargo leptos build
