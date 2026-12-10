/* Payload entry, linked in front of Rust's main with -Wl,--wrap=main. elfldr starts a payload
 * with no arguments and no terminal; this names the process and hands over to the Rust main. */
#include <pthread.h>
#include <sys/syscall.h>
#include <unistd.h>

#define PROC_NAME "kraken-mount.elf"

extern int __real_main(int argc, char **argv);

/* On the PS5 the process list shows the name of whichever thread named itself last (measured by
 * PS5Upload, its issue #593), so a std thread name ("files", via the shim's pthread_setname_np)
 * takes the process name instead (linker.sh). std only names its own thread; others are dropped. */
void __wrap_pthread_set_name_np(pthread_t thread, const char *name) {
    (void)name;
    if (pthread_equal(thread, pthread_self()))
        syscall(SYS_thr_set_name, -1L, PROC_NAME);
}

int __wrap_main(int argc, char **argv) {
    /* elfldr names raw-byte payloads "payload.elf"; thr_set_name(-1) renames the process, as
     * elfldr's own elfldr_set_procname does. */
    syscall(SYS_thr_set_name, -1L, PROC_NAME);
    return __real_main(argc, argv);
}
