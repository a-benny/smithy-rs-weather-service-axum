SMITHY_RS_ROOT ?= $(CURDIR)/dependencies/smithy-rs
SMITHY_RS_RUNTIME := $(abspath $(SMITHY_RS_ROOT)/rust-runtime)

.PHONY: publish-codegen-jar
publish-codegen-jar:
	@test -d "$(SMITHY_RS_ROOT)/rust-runtime" || { echo "smithy-rs is missing. Clone it into dependencies/smithy-rs first."; exit 1; }
	SMITHY_RS_ROOT="$(SMITHY_RS_ROOT)" scripts/prepare-smithy-rs-codegen.sh

.PHONY: smithy-build
smithy-build:
	@test -d "$(SMITHY_RS_ROOT)/rust-runtime" || { echo "smithy-rs is missing. Clone it into dependencies/smithy-rs first."; exit 1; }
	SMITHY_RS_ROOT="$(SMITHY_RS_ROOT)" scripts/sync-smithy-build-codegen-version.sh
	cd models && SMITHY_RS_RUNTIME="$(SMITHY_RS_RUNTIME)" ../scripts/smithy-java21.sh build

.PHONY: check
check: smithy-build
	cargo check

.PHONY: clean
clean:
	cargo clean
	cd models&& ../scripts/smithy-java21.sh clean

.PHONY: run-server
run-server: smithy-build
	cargo run --bin weather-server

.PHONY: run-client
run-client:
	cargo run --bin weather-client
