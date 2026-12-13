/* SPDX-License-Identifier: GPL-3.0-or-later */
/* samples/we_dll_test/lx32.c - LX32.DLL, a 32-bit DLL, which a WE program
 * may not load (ERROR_BAD_EXE_FORMAT, ADR-0198). */
#define INCL_DOS
#include <os2.h>

ULONG APIENTRY Lx32Answer(void)
{
    return 42;
}
