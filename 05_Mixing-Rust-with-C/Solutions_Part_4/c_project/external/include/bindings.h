#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

typedef struct TuneConfig {
  uint16_t pulse_width;
  uint8_t duration;
} TuneConfig;

void report(const struct TuneConfig *config);
