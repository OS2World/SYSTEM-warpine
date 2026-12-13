/* SPDX-License-Identifier: GPL-3.0-or-later */
/* samples/we_dll_test/we_dyn.c - WE_DYN.DLL, the WE DLL we_dll_test.exe
 * loads with DosLoadModule (ADR-0198). Its own _DLL_InitTerm (without the
 * SDK's start-up) takes the module handle in RDI and the flag in RSI
 * (System V): it keeps the handle at initialization, and says so at
 * termination, which DosFreeModule calls. */
#define INCL_DOS
#include <os2.h>

static ULONG inits;
static ULONG module;

static void say(const char *s)
{
    ULONG n = 0, w;
    while (s[n]) n++;
    DosWrite(1, (PVOID)s, n, &w);
}

ULONG APIENTRY _DLL_InitTerm(ULONG hmod, ULONG flag)
{
    if (flag == 0) {
        inits++;
        module = hmod;
        return 1;
    }
    if (flag == 1) {
        say(hmod == module ? "we_dyn: terminated, its handle as at initialization\r\n"
                           : "we_dyn: terminated with another handle\r\n");
        return 1;
    }
    return 0;
}

ULONG APIENTRY WeDynTriple(ULONG x)
{
    return 3 * x;
}

ULONG APIENTRY WeDynModule(void)
{
    return module;
}

ULONG APIENTRY WeDynInits(void)
{
    return inits;
}
