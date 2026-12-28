# Optional native Rust Magic2/LOLZ CLS plugin.
# Build this on an ARM64 host with Rust installed:
#   make arm64
#
# The farc-core dependency is MIT OR Apache-2.0; the adapter and shared CLS
# SDK remain under the repository's GPL-2.0-only license.

CARGO ?= cargo
CARGO_TARGET_DIR ?= ../build/obj_farc_magic2
export CARGO_TARGET_DIR

OUT_LIN ?= ../build/linux/cls-magic2.so
OUT_ARM ?= ../build/linux-arm64/cls-magic2.so

.PHONY: linux arm64 test clean

linux:
	@mkdir -p "$(dir $(OUT_LIN))"
	$(CARGO) build --release
	cp "$(CARGO_TARGET_DIR)/release/libcls_magic2.so" "$(OUT_LIN)"

arm64:
	@test "$$(uname -m)" = "aarch64" || { echo "Build this target on an AArch64 Linux host (or use cargo with an AArch64 cross target)."; exit 1; }
	@mkdir -p "$(dir $(OUT_ARM))"
	$(CARGO) build --release
	cp "$(CARGO_TARGET_DIR)/release/libcls_magic2.so" "$(OUT_ARM)"

test:
	$(CARGO) test

clean:
	rm -rf "$(CARGO_TARGET_DIR)" "$(OUT_LIN)" "$(OUT_ARM)"
