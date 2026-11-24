// read(), write(), isatty(),
// STDIN_FILENO, STDOUT_FILENO, STDERR_FILENO
#include <unistd.h>

// tcgetattr(), tcsetattr(), TCSAFLUSH, ECHO
#include <termios.h>

// atexit()
#include <stdlib.h>

#include <stdbool.h>

// iscntrl()
#include <ctype.h>

// printf(), perror()
#include <stdio.h>

// errno, EAGAIN
#include <errno.h>

// ioctl(), TIOCGWINSZ, winsize
#include <sys/ioctl.h>

/*** MACROS ***/
#define STR_AND_SIZE(str) (str), sizeof (str)
#define VT100_CLEAR_ALL "\x1b[2J"
#define VT100_CURSOR_REPORT "\x1b[6n"
#define VT100_MOVE_CURSOR_START "\x1b[H"
#define VT100_MOVE_CURSOR_END "\x1b[999C\x1b[999B"
#define VT100_MOVE_CURSOR(x, y) ("\x1b[" x ";" y "H")

/*** TYPES ***/
typedef struct termios termios_t;
typedef struct winsize winsize_t;

typedef struct {
    int rows;
    int cols;

    bool prev_state_saved;
    termios_t prev_state;
} editor_config_t;

void planck_write(char *data, size_t len);

/*** TERMINAL ***/
editor_config_t cfg = {0};

void fatal(const char *msg) {
    perror(msg);
    exit(1);
}

void disable_raw_mode(void) {
    if (!cfg.prev_state_saved) return;
    planck_write(STR_AND_SIZE(VT100_CLEAR_ALL));
    fflush(stdout);
    if (tcsetattr(STDIN_FILENO, TCSAFLUSH, &cfg.prev_state) == -1) {
        fatal("tcsetattr (disable_raw_mode)");
    }
}

void enable_raw_mode(void) {
    if (cfg.prev_state_saved) return;
    if (tcgetattr(STDIN_FILENO, &cfg.prev_state) == -1) {
        fatal("tcgetattr (enable_raw_mode)");
    }
    atexit(disable_raw_mode);

    termios_t state = cfg.prev_state;

    // ICANON: read() byte-by-byte instead of line-by-line
    // ISIG: disable ctrl-c, ctrl-z
    // IEXTEN: disable ctrl-v / ctrl-o (on macos)
    // These macros are untyped, so we *should* explicitly cast them
    state.c_lflag &= ~(tcflag_t)(ECHO | ICANON | ISIG | IEXTEN);

    // IXON: legacy feature to disable ctrl-s / ctrl-q behavior
    // ICRNL: disable ctrl-j as carriage return and ctrl-m as new line
    // BRKINT: break on sigint
    // INPCK: parity checking, mostly legacy
    // ISTRIP: 8th bit of each input byte is set to 0. Probably off.
    state.c_iflag &= ~(tcflag_t)(IXON | ICRNL | BRKINT | INPCK | ISTRIP);

    // OPOST: do not convert '\n' into "\r\n"
    state.c_oflag &= ~(tcflag_t)(OPOST);

    // CS8: character size is 8 bits
    state.c_cflag |= (tcflag_t) CS8;

    // Min bytes to read()
    state.c_cc[VMIN]  = 0;
    // Max time to wait before read() returns, in tenths of a second
    // 1 = 100 ms
    state.c_cc[VTIME] = 1;

    // TCSAFLUSH: apply on flush (possible: now, drain, flush)
    if (tcsetattr(STDIN_FILENO, TCSAFLUSH, &state) == -1) {
        fatal("tcsetattr (enable_raw_mode)");
    }
}

char planck_read_key(void) {
    long num_read;
    char c;
    while ((num_read = read(STDIN_FILENO, &c, 1)) != 1) {
        if (num_read == -1 && errno != EAGAIN) {
            fatal("read (planck_read_key)");
        }
    }
    return c;
}

int get_window_size(int *rows, int *cols) {
    winsize_t size;
    if (ioctl(STDOUT_FILENO, TIOCGWINSZ, &size) != -1 && size.ws_col != 0) {
        *cols = size.ws_col;
        *rows = size.ws_row;
        return 0;
    }
    // Fallback to cursor report
    planck_write(STR_AND_SIZE(VT100_MOVE_CURSOR_END));
    planck_write(STR_AND_SIZE(VT100_CURSOR_REPORT));
    char buf[16];
    for (unsigned int i = 0; i < (sizeof buf) - 1; i++) {
        if (read(STDIN_FILENO, &buf[i], 1) != 1 || buf[i] == 'R') break;
    }
    buf[(sizeof buf) - 1] = '\0';
    if (sscanf(&buf[2], "%d;%d", rows, cols) != 2) return -1;
    return 0;
}

/*** INPUT ***/
void planck_process_keypress(void) {
    char c = planck_read_key();
    if (c == '\0') return;

    switch (c) {
        case CTRL('q'): {
            exit(0);
        }
        default: {
            // if (iscntrl(c)) {
            //     printf("\\u{%04x}\r\n", c);
            // } else {
            //     printf("\\u{%04x} '%c'\r\n", c, c);
            // }
        }
    }
}

/*** OUTPUT ***/
void planck_write(char *data, size_t len) {
    if (write(STDOUT_FILENO, data, len) != len) {
        fatal("write (planck_write)");
    }
}

void planck_render_screen(void) {
    planck_write(STR_AND_SIZE(VT100_CLEAR_ALL));
    planck_write(STR_AND_SIZE(VT100_MOVE_CURSOR_START));

    int rows = cfg.rows;
    int lineno_digits = 1;
    while (rows >= 10) {
        rows /= 10;
        lineno_digits++;
    }
    for (int row = 1; row < cfg.rows; row++) {
        printf(" \x1b[90m%*d  ~\x1b[39m\r\n", lineno_digits, row);
    }
    printf(" \x1b[90m%d  $\x1b[39m", cfg.rows);
    fflush(stdout);
    planck_write(STR_AND_SIZE(VT100_MOVE_CURSOR_START));
    fflush(stdout);
}

/*** INIT ***/
int main(int argc, char **argv) {
    if (!isatty(STDIN_FILENO) || !isatty(STDOUT_FILENO)) {
        fprintf(stderr, "stdin and stdout should be from a valid terminal");
        exit(1);
    }

    enable_raw_mode();
    if (get_window_size(&cfg.rows, &cfg.cols) == -1) {
        fatal("get_window_size (main)");
    }

    while (true) {
        planck_render_screen();
        planck_process_keypress();
    }

    return 0;
}
