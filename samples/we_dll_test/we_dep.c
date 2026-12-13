/* SPDX-License-Identifier: GPL-3.0-or-later */
/* samples/we_dll_test/we_dep.c - WE_DEP.DLL, a WE DLL that WE_DLL.DLL
 * imports (ADR-0198): it initializes before WE_DLL, through the SDK's
 * WE start-up ($(OS2_WE_DLL0)), which calls __dll_initialize. */
#define INCL_DOS
#include <os2.h>

static ULONG inits;

int __dll_initialize(void)
{
    inits++;
    return 1;
}

ULONG APIENTRY WeDepInits(void)
{
    return inits;
}

ULONG APIENTRY WeDepSquare(ULONG x)
{
    return x * x;
}
