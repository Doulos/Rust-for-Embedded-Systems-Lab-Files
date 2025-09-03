#ifndef CRYPTO_H
#define CRYPTO_H

#include <stdint.h>
#include <stddef.h>

void lfsr_xor_encrypt(uint8_t *data, uint32_t len);
void lfsr_xor_decrypt(uint8_t *data, uint32_t len);

uint32_t lfsr_init(uint32_t seed);
uint32_t lfsr_next(uint32_t lfsr);
void lfsr_xor_transform(uint8_t *data, size_t len, uint32_t seed);

#endif // CRYPTO_H

