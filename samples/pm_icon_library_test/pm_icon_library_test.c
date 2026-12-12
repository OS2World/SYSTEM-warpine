/* SPDX-License-Identifier: GPL-3.0-or-later */
/*
 * pm_icon_library_test - Warpine's icon library (ADR-0164): KDE's Breeze
 * Icons by name through WrpLoadIcon (module WARPINE, found by
 * DosQueryProcAddr: it is Warpine's own call, not OS/2's).
 *
 * Checks: the call is there; icons at 32 and 16 pels (the size read back
 * as the hot spot WinQueryPointerInfo reports, which is the icon's middle);
 * an alias name of Breeze's; an unknown name failing with
 * PMERR_RESOURCE_NOT_FOUND; WinDestroyPointer; the named packs (ADR-0194)
 * by their prefix, "tango:" and "oxygen:", at both sizes, and an unknown
 * pack's prefix failing. Then a window shows a row of Breeze icons at 32
 * pels, the same at 16, and the same names from Tango and from Oxygen at
 * 32, for a golden picture; the GUI script ends it. Prints "ok: ..." or "FAIL: ...", then
 * "pm_icon_library_test: done <passed>/<total>".
 */
#define INCL_WIN
#define INCL_GPI
#define INCL_DOSMODULEMGR
#define INCL_DOSERRORS
#include <os2.h>
#include <stdio.h>

#define PMERR_RESOURCE_NOT_FOUND 0x100A
#define ICON_COUNT 6

typedef HPOINTER (APIENTRY *WRPLOADICON)( PCSZ, ULONG );

static int passed, total;
static WRPLOADICON wrp_load_icon;
static const char *names[ICON_COUNT] = {
    "folder", "drive-harddisk", "text-x-generic", "user-desktop", "printer", "help-browser"
};
static HPOINTER big[ICON_COUNT], small[ICON_COUNT], tango[ICON_COUNT], oxygen[ICON_COUNT];

static void check( const char *what, int good )
{
    total++;
    if( good ) passed++;
    printf( "%s: %s\n", good ? "ok" : "FAIL", what );
    fflush( stdout );
}

/* The icon's size, from its hot spot in the middle; 0 when none. */
static LONG icon_size( HPOINTER h )
{
    POINTERINFO pi;
    if( !h || !WinQueryPointerInfo( h, &pi ) ) return( 0 );
    return( pi.xHotspot * 2 );
}

static MRESULT EXPENTRY client_proc( HWND hwnd, ULONG msg, MPARAM mp1, MPARAM mp2 )
{
    if( msg == WM_PAINT ) {
        RECTL r;
        HPS   hps = WinBeginPaint( hwnd, NULLHANDLE, &r );
        int   i;
        WinQueryWindowRect( hwnd, &r );
        WinFillRect( hps, &r, CLR_PALEGRAY );
        for( i = 0; i < ICON_COUNT; i++ ) {
            WinDrawPointer( hps, 12 + i * 44, r.yTop - 44, big[i], DP_NORMAL );
            WinDrawPointer( hps, 20 + i * 44, r.yTop - 76, small[i], DP_NORMAL );
            WinDrawPointer( hps, 12 + i * 44, r.yTop - 120, tango[i], DP_NORMAL );
            WinDrawPointer( hps, 12 + i * 44, r.yTop - 164, oxygen[i], DP_NORMAL );
        }
        WinEndPaint( hps );
        return( 0 );
    }
    return( WinDefWindowProc( hwnd, msg, mp1, mp2 ) );
}

int main( void )
{
    HAB     hab = WinInitialize( 0 );
    HMQ     hmq = WinCreateMsgQueue( hab, 0 );
    HMODULE hmod;
    char    fail[16];
    HWND    frame, client;
    QMSG    qmsg;
    ULONG   flags = FCF_TITLEBAR | FCF_SYSMENU | FCF_BORDER | FCF_TASKLIST;
    HPOINTER h, h16;
    char    named[64];
    int     i, all = 1, packs = 1;

    check( "WrpLoadIcon in WARPINE",
           DosLoadModule( fail, sizeof( fail ), "WARPINE", &hmod ) == NO_ERROR
           && DosQueryProcAddr( hmod, 0, "WrpLoadIcon", (PFN *)&wrp_load_icon ) == NO_ERROR );
    if( !wrp_load_icon ) {
        printf( "pm_icon_library_test: done %d/%d\n", passed, total );
        return( 1 );
    }
    for( i = 0; i < ICON_COUNT; i++ ) {
        big[i] = wrp_load_icon( names[i], 0 );
        small[i] = wrp_load_icon( names[i], 16 );
        all = all && icon_size( big[i] ) == 32 && icon_size( small[i] ) == 16;
    }
    check( "icons by name: 32 pels by default, 16 when asked", all );
    check( "a size up to 24 gives 16 pels, above 24 gives 32",
           icon_size( h = wrp_load_icon( "folder", 24 ) ) == 16 && WinDestroyPointer( h )
           && icon_size( h = wrp_load_icon( "folder", 48 ) ) == 32 && WinDestroyPointer( h ) );
    check( "an alias name of Breeze's (text-plain)",
           icon_size( h = wrp_load_icon( "text-plain", 32 ) ) == 32 && WinDestroyPointer( h ) );
    WinGetLastError( hab );
    check( "an unknown name: NULLHANDLE, PMERR_RESOURCE_NOT_FOUND",
           wrp_load_icon( "no-such-icon", 32 ) == NULLHANDLE
           && ERRORIDERROR( WinGetLastError( hab ) ) == PMERR_RESOURCE_NOT_FOUND );
    for( i = 0; i < ICON_COUNT; i++ ) {
        sprintf( named, "tango:%s", names[i] );
        tango[i] = wrp_load_icon( named, 32 );
        h16 = wrp_load_icon( named, 16 );
        packs = packs && icon_size( tango[i] ) == 32 && icon_size( h16 ) == 16 && WinDestroyPointer( h16 );
        sprintf( named, "oxygen:%s", names[i] );
        oxygen[i] = wrp_load_icon( named, 32 );
        h16 = wrp_load_icon( named, 16 );
        packs = packs && icon_size( oxygen[i] ) == 32 && icon_size( h16 ) == 16 && WinDestroyPointer( h16 );
    }
    check( "the named packs by prefix: tango: and oxygen:, at 32 and 16 pels", packs );
    WinGetLastError( hab );
    check( "an unknown pack's prefix: NULLHANDLE, PMERR_RESOURCE_NOT_FOUND",
           wrp_load_icon( "papirus:folder", 32 ) == NULLHANDLE
           && ERRORIDERROR( WinGetLastError( hab ) ) == PMERR_RESOURCE_NOT_FOUND );
    check( "WinDestroyPointer frees an icon once",
           ( h = wrp_load_icon( "edit-copy", 16 ) ) != NULLHANDLE && WinDestroyPointer( h ) && !WinDestroyPointer( h ) );

    WinRegisterClass( hab, "IconLibrary", client_proc, CS_SIZEREDRAW, 0 );
    frame = WinCreateStdWindow( HWND_DESKTOP, 0, &flags, "IconLibrary", "Breeze, Tango and Oxygen Icons", 0, NULLHANDLE, 0, &client );
    WinSetWindowPos( frame, HWND_TOP, 40, 220, 300, 200, SWP_MOVE | SWP_SIZE | SWP_SHOW | SWP_ACTIVATE );
    printf( "pm_icon_library_test: done %d/%d\n", passed, total );
    fflush( stdout );
    while( WinGetMsg( hab, &qmsg, NULLHANDLE, 0, 0 ) ) WinDispatchMsg( hab, &qmsg );
    for( i = 0; i < ICON_COUNT; i++ ) {
        WinDestroyPointer( big[i] );
        WinDestroyPointer( small[i] );
        WinDestroyPointer( tango[i] );
        WinDestroyPointer( oxygen[i] );
    }
    WinDestroyWindow( frame );
    WinDestroyMsgQueue( hmq );
    WinTerminate( hab );
    return( passed == total ? 0 : 1 );
}
