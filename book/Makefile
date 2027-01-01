build_dir := book
target := wasm32-unknown-unknown
bindings := src/playground/pkg
bindgen_version := 0.2.132
target_dir := $(or $(CARGO_TARGET_DIR),../target)

.PHONY: all clean deps open watch wasm

all: deps wasm
	mdbook build

wasm:
	rustup target add $(target)
	@wasm-bindgen --version 2>/dev/null | grep -Fx 'wasm-bindgen $(bindgen_version)' || cargo install wasm-bindgen-cli --version $(bindgen_version) --locked
	cargo build --locked --lib --target $(target) --no-default-features --features wasm --profile web
	wasm-bindgen --target web --out-dir $(bindings) $(target_dir)/$(target)/web/csvpp.wasm

open: all
	mdbook serve --open

watch: deps wasm
	mdbook watch

clean:
	rm -rf $(build_dir)/ $(bindings)/

deps:
	mdbook -V 2>/dev/null || cargo install mdbook
