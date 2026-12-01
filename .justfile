default: serve

serve:
  @trunk serve --open

fmt:
  @cargo fmt

lint: fmt
  @cargo clippy -- -D warnings

test: lint
  @cargo test

build: test
  @cargo build
