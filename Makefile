SHARE_PREFIX ?= /home/mart/apps/torcs/install/share/games/torcs
LIB_PREFIX ?= /home/mart/apps/torcs/install/lib/torcs
CARGO ?= cargo
CRATE_LIB := target/release/libtutorial1.so

.PHONY: all build install

all: build

build:	
	$(CARGO) build -p tutorial1

install: build	
	install -d "$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial1"
	install -D -m 755 "$(CRATE_LIB)" \
		"$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial1/tutorial1.so"
	install -d "$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial1"
	install -m 644 "tutorial1/tutorial1.xml"\
		"$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial1/tutorial1.xml"
