// Prints macOS clocks in seconds: realtime, monotonic (counts sleep),
// monotonic_raw, uptime_raw (stops during sleep). Used by boottime.php.
#include <stdio.h>
#include <time.h>

static double s(clockid_t id) {
    struct timespec ts;
    clock_gettime(id, &ts);
    return (double)ts.tv_sec + ts.tv_nsec / 1e9;
}

int main(void) {
    double rt = s(CLOCK_REALTIME), mono = s(CLOCK_MONOTONIC);
    double raw = s(CLOCK_MONOTONIC_RAW), up = s(CLOCK_UPTIME_RAW);
    printf("%.6f %.6f %.6f %.6f\n", rt, mono, raw, up);
    return 0;
}
