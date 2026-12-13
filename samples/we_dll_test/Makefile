# SPDX-License-Identifier: GPL-3.0-or-later
# samples/we_dll_test/Makefile - WE DLLs (ADR-0198): GCC (or clang: make
# CC=clang) builds x86-64 objects with the SDK's headers; `lx-link --we
# --dll` links WE_DEP.DLL, WE_DLL.DLL (importing WE_DEP), WE_DYN.DLL and
# WE_SOM.DLL (a SOM class library's SOMInitModule),
# and `lx-link --we` the program, importing WE_DLL. LX32.DLL and
# we_dll_lx.exe are 32-bit, for the widths each side refuses. Build lx-link
# first: cargo build --bin lx_link. Run it beside its DLLs:
#   warpine we_dll_test.exe

include ../../sdk/os2.mk

BUILD ?= .
WE_CC = $(CC) $(OS2_WE_CFLAGS) -std=gnu11 -Wall -Wextra -Werror
HEADERS = $(wildcard $(WARPINE_SDK)/include/*.h $(WARPINE_SDK)/include/os2/*.h)

ifeq ($(wildcard $(LX_LINK)),)
all:
	@echo "we_dll_test: skipped, lx-link not built (cargo build --bin lx_link)"
else
all: $(BUILD)/we_dll_test.exe $(BUILD)/we_dyn.dll $(BUILD)/we_som.dll $(BUILD)/lx32.dll $(BUILD)/we_dll_lx.exe
endif

$(BUILD)/we_%.o: we_%.c $(HEADERS)
	$(WE_CC) -c $< -o $@

# WE_DEP: the SDK's WE start-up calls its __dll_initialize.
$(BUILD)/we_dep.dll: $(BUILD)/we_dep.o $(OS2_WE_DLL0) $(OS2_WE_LIBC)
	$(LX_LINK) --we --dll --gc-sections --export WeDepInits,WeDepSquare $(OS2_WE_DLL0) $< $(OS2_WE_LIBC) -o $@

# WE_DLL imports WE_DEP: its exports become imports.
$(BUILD)/we_dll.dll: $(BUILD)/we_dll.o $(BUILD)/we_dep.dll $(OS2_WE_DLL0) $(OS2_WE_LIBC)
	$(LX_LINK) --we --dll --gc-sections --export WeDllAdd,WeDllInits,WeDllDepFirst,WeDllSquarePlus,WeDllGreeting \
		$(OS2_WE_DLL0) $< $(BUILD)/we_dep.dll $(OS2_WE_LIBC) -o $@

# WE_DYN: its own _DLL_InitTerm; ordinals fixed for DosQueryProcAddr.
$(BUILD)/we_dyn.dll: $(BUILD)/we_dyn.o
	$(LX_LINK) --we --dll --gc-sections --export WeDynTriple.1,WeDynModule.2,WeDynInits.3 $< -o $@

# WE_SOM: a class library's load path for SOMLoadModule.
$(BUILD)/we_som.dll: $(BUILD)/we_som.o $(OS2_WE_DLL0) $(OS2_WE_LIBC)
	$(LX_LINK) --we --dll --gc-sections --export SOMInitModule,WeSomRecorded $(OS2_WE_DLL0) $< $(OS2_WE_LIBC) -o $@

$(BUILD)/we_dll_test.exe: $(BUILD)/we_dll_test.o $(BUILD)/we_dll.dll $(BUILD)/we_dep.dll $(OS2_WE_CRT0) $(OS2_WE_LIBC)
	$(LX_LINK) --we --gc-sections $(OS2_WE_CRT0) $< $(BUILD)/we_dll.dll $(BUILD)/we_dep.dll $(OS2_WE_LIBC) -o $@

# The 32-bit side: an LX DLL and an LX program.
$(BUILD)/lx32.o: lx32.c $(HEADERS)
	$(CC) $(OS2_CFLAGS) -std=gnu11 -Wall -Wextra -Werror -c $< -o $@

$(BUILD)/lx32.dll: $(BUILD)/lx32.o $(OS2_DLL0) $(OS2_LIBC)
	$(LX_LINK) --dll --gc-sections --export Lx32Answer $(OS2_DLL0) $< $(OS2_LIBC) -o $@

$(BUILD)/lx_we_dll_lx.o: we_dll_lx.c $(HEADERS)
	$(CC) $(OS2_CFLAGS) -std=gnu11 -Wall -Wextra -Werror -c $< -o $@

$(BUILD)/we_dll_lx.exe: $(BUILD)/lx_we_dll_lx.o $(OS2_CRT0) $(OS2_LIBC)
	$(LX_LINK) --gc-sections $(OS2_CRT0) $< $(OS2_LIBC) -o $@

clean:
	rm -f *.o *.exe *.dll *.dbg

.PHONY: all clean
