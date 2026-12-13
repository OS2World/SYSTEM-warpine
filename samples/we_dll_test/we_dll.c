/* SPDX-License-Identifier: GPL-3.0-or-later */
/* samples/we_dll_test/we_dll.c - WE_DLL.DLL, the WE DLL we_dll_test.exe
 * imports at load time (ADR-0198). It imports WE_DEP.DLL in turn, whose
 * initialization runs first; its own runs through the SDK's WE start-up
 * ($(OS2_WE_DLL0)), which calls __dll_initialize. Its greeting is a
 * pointer in its data to a string of its own: an 8-byte fixup. */
#define INCL_DOS
#include <os2.h>

ULONG APIENTRY WeDepInits(void);
ULONG APIENTRY WeDepSquare(ULONG x);

static ULONG inits;
static ULONG dep_first;
static const char greeting_text[] = "hello from a WE DLL";
static const char *greeting = greeting_text;

int __dll_initialize(void)
{
    inits++;
    dep_first = WeDepInits() == 1;
    return 1;
}

ULONG APIENTRY WeDllAdd(ULONG a, ULONG b)
{
    return a + b;
}

ULONG APIENTRY WeDllInits(void)
{
    return inits;
}

ULONG APIENTRY WeDllDepFirst(void)
{
    return dep_first;
}

ULONG APIENTRY WeDllSquarePlus(ULONG x)
{
    return WeDepSquare(x) + 1;
}

const char *APIENTRY WeDllGreeting(void)
{
    return greeting;
}
