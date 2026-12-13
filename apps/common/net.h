/* SPDX-License-Identifier: GPL-3.0-or-later */
/*
 * net.h - what the network tools write alike at both widths: a 32-bit
 * program's sockets are TCP/IP 4.0's (SO32DLL / TCP32DLL: soclose, int
 * lengths), a WE program's TCPIP64's POSIX ones (close, socklen_t;
 * ADR-0181).
 */
#ifndef APPS_COMMON_NET_H
#define APPS_COMMON_NET_H

#include <types.h>
#include <sys/socket.h>

#if defined(__x86_64__)
#include <unistd.h>
/* A socket address's length, as recvfrom and accept take it. */
typedef socklen_t app_socklen_t;
static __inline__ int close_socket(int s) { return close(s); }
#else
typedef int app_socklen_t;
static __inline__ int close_socket(int s) { return soclose(s); }
#endif

#endif /* APPS_COMMON_NET_H */
