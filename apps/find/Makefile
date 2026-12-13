# SPDX-License-Identifier: GPL-3.0-or-later
# apps/find/Makefile - FIND.EXE (ADR-0152 addendum), built with Warpine's SDK by GCC
# or clang (make CC=clang); BUILD is where everything goes. Build the
# linker first: cargo build --bin lx_link.
include ../../sdk/os2.mk

BUILD  ?= .
CFLAGS  = $(OS2_CFLAGS) -std=gnu11 -Wall -Wextra -I../common

ifeq ($(wildcard $(LX_LINK)),)
all:
	@echo "find: skipped, lx-link not built (cargo build --bin lx_link)"
else
all: $(BUILD)/find.exe
endif

$(BUILD)/find.o: find.c ../common/lines.h $(wildcard $(WARPINE_SDK)/include/*.h $(WARPINE_SDK)/include/*/*.h)
	$(CC) $(CFLAGS) -c $< -o $@

$(BUILD)/find.exe: $(BUILD)/find.o $(OS2_CRT0) $(OS2_LIBC)
	$(LX_LINK) --gc-sections $(OS2_CRT0) $< $(OS2_LIBC) -o $@

# `make install` (ADR-0152 addendum): C:\WARPINE\BIN on Warpine's drive C, which the
# default PATH names.
XDG_DATA_HOME ?= $(HOME)/.local/share
DRIVE_C       ?= $(XDG_DATA_HOME)/warpine/drive_c
INSTALL_DIR    = $(DRIVE_C)/WARPINE/BIN

install: $(BUILD)/find.exe
	mkdir -p "$(INSTALL_DIR)"
	cp $(BUILD)/find.exe "$(INSTALL_DIR)/FIND.EXE"

# The same program as a WE program (Warpine Executable, 64-bit; ADR-0148
# addendum): `make we` builds $(BUILD)/find_we.exe with the SDK's C runtime
# built as x86-64 code (`make -C ../../sdk we`).
WE_CFLAGS = $(OS2_WE_CFLAGS) -std=gnu11 -Wall -Wextra -I../common

ifeq ($(wildcard $(LX_LINK)),)
we:
	@echo "find: WE build skipped, lx-link not built (cargo build --bin lx_link)"
else
we: $(BUILD)/find_we.exe
endif

$(BUILD)/find_we.o: find.c ../common/lines.h $(wildcard $(WARPINE_SDK)/include/*.h $(WARPINE_SDK)/include/*/*.h)
	$(CC) $(WE_CFLAGS) -c $< -o $@

$(BUILD)/find_we.exe: $(BUILD)/find_we.o $(OS2_WE_CRT0) $(OS2_WE_LIBC)
	$(LX_LINK) --we --gc-sections $(OS2_WE_CRT0) $< $(OS2_WE_LIBC) -o $@

# `make install-we`: the WE program installed in its place, under the
# same name.
install-we: $(BUILD)/find_we.exe
	mkdir -p "$(INSTALL_DIR)"
	cp $(BUILD)/find_we.exe "$(INSTALL_DIR)/FIND.EXE"

clean:
	rm -f *.o *.exe

.PHONY: all clean install we install-we
