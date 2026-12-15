VERSION := v4.3.0-beta.2
ANDROID_API := 28
ANDROID_TARGET := aarch64-linux-android
UNAME_S := $(shell uname -s)
NDK_HOST := $(if $(filter Darwin,$(UNAME_S)),darwin-x86_64,linux-x86_64)
NDK_DIR ?= $(firstword $(ANDROID_NDK_LATEST_HOME) $(ANDROID_NDK_HOME) $(shell ls -d $(HOME)/Library/Android/sdk/ndk/* 2>/dev/null | tail -n 1))
NDK_BIN := $(NDK_DIR)/toolchains/llvm/prebuilt/$(NDK_HOST)/bin
ANDROID_CC := $(NDK_BIN)/aarch64-linux-android$(ANDROID_API)-clang
OPENLIST_BIN ?= /tmp/openlist_dl/openlist

.PHONY: test build-host build-android package-lite package-full package clean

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

package-lite: build-android
	rm -f PocketNAS-Pro-$(VERSION)-Lite.zip
	zip -r9 PocketNAS-Pro-$(VERSION)-Lite.zip \
		module.prop customize.sh service.sh action.sh LICENSE README.md CHANGELOG.md \
		config/config.json config/services.json \
		server/nas_server \
		-x "*.DS_Store"
	ls -lh PocketNAS-Pro-$(VERSION)-Lite.zip

package-full: build-android
	@test -f "$(OPENLIST_BIN)" || (echo "OpenList binary not found at $(OPENLIST_BIN). Download openlist-android-arm64.tar.gz first." && exit 1)
	mkdir -p bin
	cp "$(OPENLIST_BIN)" bin/openlist
	chmod 755 bin/openlist
	rm -f PocketNAS-Pro-$(VERSION)-Full.zip
	zip -r9 PocketNAS-Pro-$(VERSION)-Full.zip \
		module.prop customize.sh service.sh action.sh LICENSE README.md CHANGELOG.md \
		config/config.json config/services.json \
		server/nas_server \
		bin/openlist \
		-x "*.DS_Store"
	rm -rf bin
	ls -lh PocketNAS-Pro-$(VERSION)-Full.zip

package: package-lite package-full

clean:
	cd server && cargo clean
	rm -rf bin PocketNAS-Pro-*.zip
