/* SPDX-License-Identifier: GPL-3.0-or-later */
/* samples/we_dll_test/we_som.c - WE_SOM.DLL, a class library's load path
 * for a WE program's SOMLoadModule (ADR-0198): its SOMInitModule, called
 * System V with the version and the class name SOMLoadModule was given,
 * records them for WeSomRecorded. (It builds no class.) */
#define INCL_DOS
#include <os2.h>
#include <som.h>

static long major_seen = -1, minor_seen = -1;
static int name_seen;

static int same(const char *a, const char *b)
{
    while (*a && *a == *b) { a++; b++; }
    return *a == *b;
}

void SOMLINK SOMInitModule(long majorVersion, long minorVersion, zString className)
{
    major_seen = majorVersion;
    minor_seen = minorVersion;
    name_seen = className && same(className, "WeSomThing");
}

/* 1 when SOMInitModule ran with version 1.2 and the class's name. */
ULONG APIENTRY WeSomRecorded(void)
{
    return major_seen == 1 && minor_seen == 2 && name_seen;
}
