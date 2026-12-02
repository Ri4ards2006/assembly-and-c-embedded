# BENCHMARKS — C vs. Safe Rust vs. Goose (`assembly-and-c-embedded`)

- **Hardware:** `AMD Ryzen AI 7 350 w/ Radeon 860M` (8 Cores / 16 Threads), Arch Linux x86_64
- **Compilers:** `gcc 16.2.1`, `rustc 1.99.1`, `gooselang` (`aardappel/goose`, C++20 release build)
- **Workload:** `500,000` iterations of STM32 GPIO ODR bit-manipulation (`set_bit`/`clr_bit`/`tog_bit`), Brian Kernighan `popcount32`, bitwise CRC-32/IEEE, and `500` `RegSnapshot` records.
- **Parity Proof (bit-for-bit identical across all 3):** `snaps=500`, `total_bits=2666712`, `crc32=1892858417`.
- **Methodology:** Median & minimum wall-clock time across **7 runs** (`--release` / `-O3 -flto`).

| Implementation | Build Flags | Median (7 runs) | Min | Relative to C |
| :--- | :--- | ---: | ---: | ---: |
| **C (Original)** (`bitops_mmio.c`) | `gcc -O3 -flto` | **6.92 ms** | 6.74 ms | 1.00× |
| **Safe Rust** (`rust/src/main.rs`) | `cargo build --release` (`opt-level=3`, LTO) | 10.77 ms | 7.69 ms | 1.56× |
| **Goose** (`bitops_mmio.goose`) | `gooselang build` | 11.30 ms | 10.24 ms | 1.63× |

## Honest Takeaway
On a scalar, register-resident bit-manipulation + CRC-32 workload with minimal allocation (500 records), **C (`gcc -O3 -flto`) wins decisively**, while Safe Rust and Goose perform nearly identically (~11 ms). Goose's zero-heap data-stack architecture does not confer a speedup when allocation overhead is negligible.
