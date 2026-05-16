.PHONY: all build test lint clean deploy deploy-testnet

all: build

build:
	cargo build --target wasm32-unknown-unknown --release

test:
	cargo test

lint:
	cargo clippy --all-targets -- -D warnings
	cargo fmt --check

fmt:
	cargo fmt

clean:
	cargo clean
	rm -rf target

deploy-testnet:
	@echo "Deploying to testnet..."
	soroban contract deploy \
		--wasm target/wasm32-unknown-unknown/release/amm_pool.wasm \
		--source-identity $$SOROBAN_ACCOUNT \
		--network testnet

deploy-futurenet:
	@echo "Deploying to futurenet..."
	soroban contract deploy \
		--wasm target/wasm32-unknown-unknown/release/amm_pool.wasm \
		--source-identity $$SOROBAN_ACCOUNT \
		--network futurenet

initialize-pool:
	@echo "Initializing pool..."
	soroban contract invoke \
		--id $$AMM_POOL_CONTRACT_ID \
		--source-identity $$SOROBAN_ACCOUNT \
		--network testnet \
		-- \
		initialize \
		--admin $$ADMIN_ADDRESS \
		--token_a $$TOKEN_A_ADDRESS \
		--token_b $$TOKEN_B_ADDRESS

check-wasm-size:
	@ls -lh target/wasm32-unknown-unknown/release/amm_pool.wasm
