// C Reference for assembly-and-c-embedded bit-manipulation, MMIO & CRC-32 benchmark.
// Exact same workload as bitops_mmio.goose and rust/src/main.rs.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    uint32_t odr;
    uint32_t idr;
    uint32_t crc;
} RegSnapshot;

static inline uint32_t set_bit(uint32_t reg, uint32_t bit) { return reg | (1u << bit); }
static inline uint32_t clr_bit(uint32_t reg, uint32_t bit) { return reg & ~(1u << bit); }
static inline uint32_t tog_bit(uint32_t reg, uint32_t bit) { return reg ^ (1u << bit); }

static inline uint32_t popcount32(uint32_t x) {
    uint32_t c = 0;
    while (x) {
        x &= (x - 1u);
        c++;
    }
    return c;
}

static inline uint32_t crc32_byte(uint32_t crc, uint8_t b) {
    crc ^= (uint32_t)b;
    for (int i = 0; i < 8; i++) {
        if (crc & 1u) crc = (crc >> 1) ^ 0xEDB88320u;
        else          crc >>= 1;
    }
    return crc;
}

int main(void) {
    const int64_t iterations = 500000;
    RegSnapshot *snaps = (RegSnapshot *)malloc(500 * sizeof(RegSnapshot));
    size_t snap_len = 0;
    uint32_t odr = 0;
    uint32_t crc = 0xFFFFFFFFu;
    int64_t total_bits = 0;

    for (int64_t i = 0; i < iterations; i++) {
        uint32_t pin = (uint32_t)(i % 16);
        int64_t m = i % 3;
        if (m == 0)      odr = set_bit(odr, pin);
        else if (m == 1) odr = tog_bit(odr, pin);
        else             odr = clr_bit(odr, pin);

        crc = crc32_byte(crc, (uint8_t)(odr & 0xFFu));
        total_bits += (int64_t)popcount32(odr);

        if ((i % 1000) == 0 && snap_len < 500) {
            snaps[snap_len++] = (RegSnapshot){ odr, odr ^ 0xA5A5u, crc ^ 0xFFFFFFFFu };
        }
    }

    printf("assembly-and-c-embedded [C]     iters=%lld snaps=%zu total_bits=%lld crc32=%u\n",
           (long long)iterations, snap_len, (long long)total_bits, crc ^ 0xFFFFFFFFu);
    free(snaps);
    return 0;
}
