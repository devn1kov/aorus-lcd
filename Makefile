PREFIX  ?= /usr/local
BINDIR  := $(PREFIX)/bin
UDEVDIR := /etc/udev/rules.d
UNITDIR := /etc/systemd/user

.PHONY: build install uninstall

build:
	cargo build --release

install: build
	sudo install -Dm755 target/release/aorus-lcd-daemon $(BINDIR)/aorus-lcd-daemon
	sudo install -Dm755 target/release/aorus-lcd        $(BINDIR)/aorus-lcd
	sudo install -Dm644 dist/70-aorus-waterforce.rules  $(UDEVDIR)/70-aorus-waterforce.rules
	sudo install -Dm644 dist/aorus-lcd-daemon.service   $(UNITDIR)/aorus-lcd-daemon.service
	sudo udevadm control --reload
	sudo udevadm trigger
	systemctl --user daemon-reload
	systemctl --user enable --now aorus-lcd-daemon

uninstall:
	-systemctl --user disable --now aorus-lcd-daemon
	sudo rm -f $(BINDIR)/aorus-lcd-daemon $(BINDIR)/aorus-lcd
	sudo rm -f $(UDEVDIR)/70-aorus-waterforce.rules $(UNITDIR)/aorus-lcd-daemon.service
	sudo udevadm control --reload
	systemctl --user daemon-reload
