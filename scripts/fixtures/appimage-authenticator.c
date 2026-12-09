/* Test-only fixed installer authenticator. Never install on a development host
 * or ship in a package. Only a disposable container may give it a setuid bit. */
#define _GNU_SOURCE
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
#include "appimage-access-script.h"

int main(int argc, char **argv) {
    struct stat marker;
    if (getuid() == 0 || geteuid() != 0 ||
        (stat("/.dockerenv", &marker) != 0 && stat("/run/.containerenv", &marker) != 0))
        return 120;
    if (argc != 7 || strcmp(argv[1], "/bin/sh") || strcmp(argv[2], "-c") ||
        strcmp(argv[3], expected) || strcmp(argv[4], "razinux-access-installer") ||
        strlen(argv[6]) != 64 || strspn(argv[6], "0123456789abcdef") != 64)
        return 121;
    size_t n = strlen(argv[5]);
    if (n < 27 || strncmp(argv[5], "/packages/Razinux-", 18) ||
        strchr(argv[5] + 10, '/') || strcmp(argv[5] + n - 9, ".AppImage"))
        return 122;
    if (setgid(0) || setuid(0)) return 123;
    execv("/bin/sh", &argv[1]);
    return 124;
}
