# Build and install. make [build] | make install | make uninstall
# Variables: PREFIX (default /usr/local), DESTDIR (default empty), CARGO_TARGET_DIR.
# `make install` only copies: build first, as your user, never as root.

PREFIX ?= /usr/local
DESTDIR ?=
CARGO_TARGET_DIR ?= target
ID = io.github.ksysctl.KernelstubUi
BIN = $(CARGO_TARGET_DIR)/release/kernelstub-ui

# The one list of installed files: mode:source:path under PREFIX.
FILES = \
	755:$(BIN):bin/kernelstub-ui \
	644:resources/$(ID).desktop:share/applications/$(ID).desktop \
	644:resources/$(ID).metainfo.xml:share/metainfo/$(ID).metainfo.xml \
	644:resources/icons/hicolor/scalable/apps/$(ID).svg:share/icons/hicolor/scalable/apps/$(ID).svg \
	644:LICENSE:share/licenses/kernelstub-ui/LICENSE

.PHONY: build install uninstall

build:
	cargo build --release --locked

install:
	@test -f "$(BIN)" || { echo "$(BIN) not found: run 'make' first, as your user" >&2; exit 1; }
	@for f in $(FILES); do \
		mode=$${f%%:*}; rest=$${f#*:}; src=$${rest%%:*}; dest="$(DESTDIR)$(PREFIX)/$${rest#*:}"; \
		install -Dm$$mode "$$src" "$$dest" || exit 1; \
	done

uninstall:
	@for f in $(FILES); do \
		rest=$${f#*:}; rm -f "$(DESTDIR)$(PREFIX)/$${rest#*:}"; \
	done
