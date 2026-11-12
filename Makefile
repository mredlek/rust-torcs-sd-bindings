SHARE_PREFIX ?= /home/mart/apps/torcs/install/share/games/torcs
LIB_PREFIX ?= /home/mart/apps/torcs/install/lib/torcs
CARGO ?= cargo
CRATE_LIB := target/debug

.PHONY: all build install

all: build

build:	
	$(CARGO) build -p tutorial1
	$(CARGO) build -p tutorial2

install: build	
	install -d "$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial1"
	install -D -m 755 "$(CRATE_LIB)/libtutorial1.so" \
		"$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial1/tutorial1.so"
	install -d "$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial1"
	install -m 644 "tutorial1/tutorial1.xml"\
		"$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial1/tutorial1.xml"
	
	install -d "$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial2"
	install -D -m 755 "$(CRATE_LIB)/libtutorial2.so" \
		"$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial2/tutorial2.so"
	install -d "$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial2"
	install -m 644 "tutorial2/tutorial2.xml"\
		"$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial2/tutorial2.xml"
