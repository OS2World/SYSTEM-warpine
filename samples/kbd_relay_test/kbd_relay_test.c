/* SPDX-License-Identifier: GPL-3.0-or-later */
/*
 * kbd_relay_test.c — a child's keyboard input from its parent's window
 * (ADR-0014 addendum, Warpine's own).
 *
 * Run in a window (the integration test drives it with a GUI script), it
 * starts the built-in CMD.EXE with EXEC_SYNC: a child process of its own,
 * which gets the window's keys while it runs. The test types
 *     echo relayed> C:\RELAY.TXT   Enter
 *     exit                          Enter
 * into it, then z, which this program must read itself once the child
 * ended. Then the same with EXEC_ASYNCRESULT, a child not waited for by
 * the call (round four): it gets the window's keys too while it runs,
 *     echo async> C:\ASYNC.TXT     Enter
 *     exit                          Enter
 * and this program, waiting for it with DosWaitChild, reads y after it.
 * It then checks both files and paints the bottom row green (all well) or
 * red, for the test to see, and waits for the window to close.
 */

#define INCL_DOS
#define INCL_VIO
#define INCL_KBD
#include <os2.h>
#include <string.h>

#define ROWS        25
#define GREEN_BAR   0x2F
#define RED_BAR     0x4F

static void say( const char *s )
{
    VioWrtTTY( (PCH)s, strlen( s ), 0 );
}

int main( void )
{
    static char args[] = "CMD.EXE\0/K\0";
    char fail[64];
    RESULTCODES res;
    APIRET rc;
    HFILE hf;
    ULONG action, got;
    char text[32];
    KBDKEYINFO key;
    PID ended;
    BYTE attr;
    int ok = 1;

    say( "kbd_relay_test: starting CMD.EXE\r\n" );
    rc = DosExecPgm( fail, sizeof( fail ), EXEC_SYNC, (PSZ)args, NULL, &res, (PSZ)"CMD.EXE" );
    if( rc != 0 ) ok = 0;

    /* What was typed into the child reached it. */
    memset( text, 0, sizeof( text ) );
    if( DosOpen( (PSZ)"C:\\RELAY.TXT", &hf, &action, 0, FILE_NORMAL, OPEN_ACTION_FAIL_IF_NEW | OPEN_ACTION_OPEN_IF_EXISTS,
                 OPEN_ACCESS_READONLY | OPEN_SHARE_DENYNONE, NULL ) == 0 ) {
        DosRead( hf, text, sizeof( text ) - 1, &got );
        DosClose( hf );
    }
    if( strncmp( text, "relayed", 7 ) != 0 ) ok = 0;

    /* The window's keys are this program's again. */
    say( "kbd_relay_test: the child ended; press z\r\n" );
    memset( &key, 0, sizeof( key ) );
    if( KbdCharIn( &key, IO_WAIT, 0 ) != 0 || key.chChar != 'z' ) ok = 0;

    /* A child not waited for by DosExecPgm gets the keys while it runs. */
    say( "kbd_relay_test: starting CMD.EXE (EXEC_ASYNCRESULT)\r\n" );
    rc = DosExecPgm( fail, sizeof( fail ), EXEC_ASYNCRESULT, (PSZ)args, NULL, &res, (PSZ)"CMD.EXE" );
    if( rc != 0 ) ok = 0;
    else if( DosWaitChild( DCWA_PROCESS, DCWW_WAIT, &res, &ended, res.codeTerminate ) != 0 ) ok = 0;
    memset( text, 0, sizeof( text ) );
    if( DosOpen( (PSZ)"C:\\ASYNC.TXT", &hf, &action, 0, FILE_NORMAL, OPEN_ACTION_FAIL_IF_NEW | OPEN_ACTION_OPEN_IF_EXISTS,
                 OPEN_ACCESS_READONLY | OPEN_SHARE_DENYNONE, NULL ) == 0 ) {
        DosRead( hf, text, sizeof( text ) - 1, &got );
        DosClose( hf );
    }
    if( strncmp( text, "async", 5 ) != 0 ) ok = 0;
    say( "kbd_relay_test: the second child ended; press y\r\n" );
    memset( &key, 0, sizeof( key ) );
    if( KbdCharIn( &key, IO_WAIT, 0 ) != 0 || key.chChar != 'y' ) ok = 0;

    say( ok ? "kbd_relay_test: ok\r\n" : "kbd_relay_test: FAIL\r\n" );
    attr = ok ? GREEN_BAR : RED_BAR;
    VioWrtNAttr( &attr, 80, ROWS - 1, 0, 0 );

    /* Until the window closes. */
    KbdCharIn( &key, IO_WAIT, 0 );
    return ok ? 0 : 1;
}
