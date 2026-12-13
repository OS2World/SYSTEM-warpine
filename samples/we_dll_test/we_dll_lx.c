/* SPDX-License-Identifier: GPL-3.0-or-later */
/* samples/we_dll_test/we_dll_lx.c - a 32-bit LX program that tries to load
 * WE_DYN.DLL, a WE DLL: refused with ERROR_BAD_EXE_FORMAT (ADR-0198),
 * while LX32.DLL loads. */
#define INCL_DOS
#include <os2.h>

static void say(const char *s)
{
    ULONG n = 0, w;
    while (s[n]) n++;
    DosWrite(1, (PVOID)s, n, &w);
}

static void check(const char *what, int ok)
{
    say(ok ? "ok   " : "FAIL ");
    say(what);
    say("\r\n");
}

int main(void)
{
    char fail[32];
    HMODULE h = 1;
    check("a WE DLL is refused (ERROR_BAD_EXE_FORMAT)",
          DosLoadModule(fail, sizeof fail, "WE_DYN", &h) == ERROR_BAD_EXE_FORMAT && h == 0);
    check("an LX DLL loads", DosLoadModule(fail, sizeof fail, "LX32", &h) == NO_ERROR && h != 0
          && DosFreeModule(h) == NO_ERROR);
    say("we_dll_lx: done\r\n");
    return 0;
}
