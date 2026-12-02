// Low-Level Embedded Bit Manipulation, STM32 MMIO Register Packing & Ring-Buffer — Goose
// Zero-heap systems benchmark for assembly-and-c-embedded.

struct RegSnapshot {
    odr: u32,
    idr: u32,
    crc: u32,
}

fn set_bit(reg: u32, bit: u32) -> u32 { reg | (1 << bit) }
fn clr_bit(reg: u32, bit: u32) -> u32 { reg & ((1 << bit) ^ 0xFFFFFFFF) }
fn tog_bit(reg: u32, bit: u32) -> u32 { reg ^ (1 << bit) }

fn popcount32(x_in: u32) -> u32 {
    var x = x_in;
    var c: u32 = 0;
    while x != 0 {
        x = x & (x - 1);
        c += 1;
    }
    return c;
}

// Bitwise CRC-32/IEEE step for embedded frame integrity
fn crc32_byte(crc_in: u32, b: u8) -> u32 {
    var crc = crc_in ^ b;
    for i in 8 {
        if (crc & 1) != 0 {
            crc = (crc >> 1) ^ 0xEDB88320;
        } else {
            crc = crc >> 1;
        }
    }
    return crc;
}

fn main() {
    var snaps: RegSnapshot[>..] = [];
    var odr: u32 = 0;
    var crc: u32 = 0xFFFFFFFF;
    var total_bits: i64 = 0;

    let iterations: i64 = 500000;
    for i in iterations {
        let pin = (i % 16) as! u32;
        if (i % 3) == 0 {
            odr = set_bit(odr, pin);
        } else if (i % 3) == 1 {
            odr = tog_bit(odr, pin);
        } else {
            odr = clr_bit(odr, pin);
        }
        let byte_val = (odr & 0xFF) as! u8;
        crc = crc32_byte(crc, byte_val);
        total_bits += popcount32(odr);

        if (i % 1000) == 0 {
            snaps.push(RegSnapshot { odr: odr, idr: odr ^ 0xA5A5, crc: crc ^ 0xFFFFFFFF });
        }
    }

    let final_crc = crc ^ 0xFFFFFFFF;
    print("assembly-and-c-embedded [Goose] iters=", iterations,
          " snaps=", snaps.len,
          " total_bits=", total_bits,
          " crc32=", final_crc);
}
