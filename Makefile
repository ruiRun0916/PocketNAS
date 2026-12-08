VERSION := v4.0.0
ANDROID_API := 28
ANDROID_TARGET := aarch64-linux-android
NDK_DIR ?= $(shell ls -d $(HOME)/Library/Android/sdk/ndk/* 2>/dev/null | tail -n 1)
NDK_BIN := $(NDK_DIR)/toolchains/llvm/prebuilt/darwin-x86_64/bin
ANDROID_CC := $(NDK_BIN)/aarch64-linux-android$(ANDROID_API)-clang

.PHONY: test build-host build-android package clean

test:
	cd server && cargo test

build-host:
	cd server && cargo build --release

build-android:
	@test -x "$(ANDROID_CC)" || (echo "Android NDK clang not found at $(ANDROID_CC). Set NDK_DIR." && exit 1)
	cd server && \
		CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$(ANDROID_CC)" \
		CC_aarch64_linux_android="$(ANDROID_CC)" \
		cargo build --release --target $(ANDROID_TARGET)
	cp server/target/$(ANDROID_TARGET)/release/nas_server server/nas_server
	chmod 755 server/nas_server
	ls -lh server/nas_server

package: build-android
	rm -f PocketNAS-Pro-$(VERSION).zip
	zip -r9 PocketNAS-Pro-$(VERSION).zip \
		module.prop customize.sh service.sh action.sh LICENSE README.md CHANGELOG.md \
		config/config.json config/services.json \
		server/nas_server \
		-x "*.DS_Store"
	ls -lh PocketNAS-Pro-$(VERSION).zip

clean:
	cd server && cargo clean
	rm -f PocketNAS-Pro-*.zip
