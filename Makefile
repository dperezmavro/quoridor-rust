BINDIR="bin/"
WASM_DIR="${BINDIR}/wasm"
ASSET_DIR="${WASM_DIR}/assets"

default:
	make fmt
	make lint
	make test

lint:
	prek  run --all-files
	cargo clippy --fix --allow-dirty

fmt:
	cargo fmt

test:
	cargo test

test-cover:
	cargo tarpaulin --out html


bindir:
	mkdir -p "${WASM_DIR}"
	mkdir -p "${ASSET_DIR}"

wasm:
	make bindir
	cargo build --release --target wasm32-unknown-unknown
	cp \
		target/wasm32-unknown-unknown/release/quoridor-rust.wasm \
		src/wasm-release/* \
		${WASM_DIR}/
	cp assets/digital-7.ttf ${ASSET_DIR}/

run_wasm:
	make wasm
	cd ${WASM_DIR} && basic-http-server .

build_dev:
	cargo build --profile dev

build_release:
	cargo build --profile release
