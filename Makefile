ARCH := aarch64-unknown-linux-gnu
TARGET := target/$(ARCH)/release/rpi-fan
PREFIX := /usr/local
INSTALL_DIR := $(DESTDIR)$(PREFIX)/bin/

.PHONY: all
all: release

# .PHONY: release
# release:
# 	cargo build --release

.PHONY: release
release:
	cargo build --release --target $(ARCH)

.PHONY: install
install:
	mkdir -p $(INSTALL_DIR)
	install -m 755 $(TARGET) $(INSTALL_DIR)
