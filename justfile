all: fmt clippy build

fmt:
  cargo fmt -- --check

clippy:
  cargo clippy -- -D warnings

build:
  cargo build
  cargo build --release

clean:
  cargo clean
