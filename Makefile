SHARE_PREFIX ?= /home/mart/apps/torcs/install/share/games/torcs
LIB_PREFIX ?= /home/mart/apps/torcs/install/lib/torcs
CARGO ?= cargo
CRATE_LIB := target/debug

.PHONY: all build install

all: build

build:	
	$(CARGO) build -p tutorial1
	$(CARGO) build -p tutorial2
	$(CARGO) build -p tutorial3
	$(CARGO) build -p tutorial4
	$(CARGO) build -p tutorial5
	$(CARGO) build -p tutorial6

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

	install -d "$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial3"
	install -D -m 755 "$(CRATE_LIB)/libtutorial3.so" \
		"$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial3/tutorial3.so"
	install -d "$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial3"
	install -m 644 "tutorial3/tutorial3.xml"\
		"$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial3/tutorial3.xml"

	install -d "$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial4"
	install -D -m 755 "$(CRATE_LIB)/libtutorial4.so" \
		"$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial4/tutorial4.so"
	install -d "$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial4"
	install -m 644 "tutorial4/tutorial4.xml"\
		"$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial4/tutorial4.xml"

	install -d "$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial5"
	install -D -m 755 "$(CRATE_LIB)/libtutorial5.so" \
		"$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial5/tutorial5.so"
	install -d "$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial5"
	install -m 644 "tutorial5/tutorial5.xml"\
		"$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial5/tutorial5.xml"

	install -d "$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial6"
	install -D -m 755 "$(CRATE_LIB)/libtutorial6.so" \
		"$(DESTDIR)$(LIB_PREFIX)/drivers/tutorial6/tutorial6.so"
	install -d "$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial6"
	install -m 644 "tutorial6/tutorial6.xml"\
		"$(DESTDIR)$(SHARE_PREFIX)/drivers/tutorial6/tutorial6.xml"
