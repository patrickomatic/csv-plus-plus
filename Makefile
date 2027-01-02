bench_output := target/criterion
version := $(shell awk -F'"' '/^version *=/ {print $$2; exit}' Cargo.toml)

.PHONY: all bench buildci builddev check-release clean install cov publish

all: builddev

builddev:
	cargo doc --lib
	cargo clippy -- -D warnings
	cargo fmt --all -- --check
	cargo test

buildci:
	cargo clippy --workspace -- -D warnings
	cargo fmt --all -- --check
	cargo llvm-cov --all-features --workspace --lcov --output-path lcov.info

bench:
	RUST_BACKTRACE=1 cargo bench --bench eval_fill -- --profile-time=5
	open $(bench_output)/report/index.html
	open $(bench_output)/eval_fill/profile/flamegraph.svg

install:
	cargo install --path .

clean:
	cargo clean

cov:
	cargo llvm-cov

check-release:
	dist generate --mode ci --check
	dist plan --tag=v${version}
	cargo build --locked --profile dist --bin csvpp

publish: check-release builddev
ifneq ($(SKIP_CSVP),1)
	$(MAKE) -C csvp/ publish
endif
	cargo publish
ifneq ($(MANUAL_TAG),1)
	git tag -as v${version} -m "${version}"
else
	@echo 'Sign the release with git tag -as v${version} -m "${version}"'
endif
