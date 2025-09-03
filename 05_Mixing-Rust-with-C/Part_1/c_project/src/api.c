
#include "api.h"

#define LFSR_SEED 0xABCD1234
#define LFSR_POLY 0xB4BCD35C

uint32_t lfsr_init(uint32_t seed) {
    return seed;
}

uint32_t lfsr_next(uint32_t lfsr) {
    uint32_t lsb = lfsr & 1;
    lfsr >>= 1;
    if (lsb) {
        lfsr ^= LFSR_POLY;
    }
    return lfsr;
}

void lfsr_xor_transform(uint8_t *data, size_t len, uint32_t seed) {
    uint32_t lfsr = lfsr_init(seed);
    for (size_t i = 0; i < len; ++i) {
        data[i] ^= (uint8_t)lfsr;
        lfsr = lfsr_next(lfsr);
    }
}

void lfsr_xor_encrypt(uint8_t *data, uint32_t len) {
    lfsr_xor_transform(data, len, LFSR_SEED);
}

void lfsr_xor_decrypt(uint8_t *data, uint32_t len) {
    lfsr_xor_transform(data, len, LFSR_SEED);
}

