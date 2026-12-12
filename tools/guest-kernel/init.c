/*
 * Copyright (c) 2026 Syed Hamza Ali Shah. All rights reserved.
 * Proprietary Romi CI test /init binary (zero libc dependency, raw x86-64 Linux syscalls).
 */

typedef long i64;
typedef unsigned long u64;

#define SYS_write 1L
#define SYS_close 3L
#define SYS_mknod 133L
#define SYS_sync 162L
#define SYS_reboot 169L
#define SYS_exit_group 231L
#define SYS_openat 257L

#define AT_FDCWD (-100L)
#define O_RDWR 2L
#define S_IFCHR 0020000L
#define CONSOLE_MODE (S_IFCHR | 0600L)
#define CONSOLE_DEV ((5L << 8) | 1L)

#define LINUX_REBOOT_MAGIC1 0xfee1deadUL
#define LINUX_REBOOT_MAGIC2 672274793UL
#define LINUX_REBOOT_CMD_RESTART 0x01234567UL

static inline i64 syscall1(i64 nr, u64 a1) {
    i64 ret;
    __asm__ volatile("syscall"
                     : "=a"(ret)
                     : "a"(nr), "D"(a1)
                     : "rcx", "r11", "memory");
    return ret;
}

static inline i64 syscall3(i64 nr, u64 a1, u64 a2, u64 a3) {
    i64 ret;
    __asm__ volatile("syscall"
                     : "=a"(ret)
                     : "a"(nr), "D"(a1), "S"(a2), "d"(a3)
                     : "rcx", "r11", "memory");
    return ret;
}

static inline i64 syscall4(i64 nr, u64 a1, u64 a2, u64 a3, u64 a4) {
    i64 ret;
    register u64 r10 __asm__("r10") = a4;
    __asm__ volatile("syscall"
                     : "=a"(ret)
                     : "a"(nr), "D"(a1), "S"(a2), "d"(a3), "r"(r10)
                     : "rcx", "r11", "memory");
    return ret;
}

void init_main(void) {
    static const char console_path[] = "/dev/console";
    static const char banner[] = "ROMI INIT OK\n";
    const u64 banner_len = sizeof(banner) - 1;

    (void)syscall3(SYS_mknod, (u64)console_path, (u64)CONSOLE_MODE, (u64)CONSOLE_DEV);

    i64 fd = syscall4(SYS_openat, (u64)AT_FDCWD, (u64)console_path, (u64)O_RDWR, 0);
    if (fd < 0) {
        fd = 1;
    }

    u64 written = 0;
    while (written < banner_len) {
        i64 n = syscall3(SYS_write, (u64)fd, (u64)(banner + written), banner_len - written);
        if (n <= 0) {
            break;
        }
        written += (u64)n;
    }

    if (fd > 2) {
        (void)syscall1(SYS_close, (u64)fd);
    }

    (void)syscall1(SYS_sync, 0);
    (void)syscall4(SYS_reboot, LINUX_REBOOT_MAGIC1, LINUX_REBOOT_MAGIC2, LINUX_REBOOT_CMD_RESTART, 0);
    (void)syscall1(SYS_exit_group, 0);
    for (;;) {
        __asm__ volatile("pause" ::: "memory");
    }
}

__asm__(
    ".globl _start\n"
    "_start:\n"
    "  andq $-16, %rsp\n"
    "  call init_main\n"
    "1:\n"
    "  pause\n"
    "  jmp 1b\n"
);
