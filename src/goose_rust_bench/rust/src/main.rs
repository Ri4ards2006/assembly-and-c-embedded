#[derive(Debug, Clone, Copy)]
pub struct RegSnapshot {
    pub odr: u32,
    pub idr: u32,
    pub crc: u32,
}

#[inline]
pub fn set_bit(reg: u32, bit: u32) -> u32 {
    reg | (1u32 << bit)
}

#[inline]
pub fn clr_bit(reg: u32, bit: u32) -> u32 {
    reg & !(1u32 << bit)
}

#[inline]
pub fn tog_bit(reg: u32, bit: u32) -> u32 {
    reg ^ (1u32 << bit)
}

#[inline]
pub fn popcount32(mut x: u32) -> u32 {
    let mut c = 0u32;
    while x != 0 {
        x &= x - 1;
        c += 1;
    }
    c
}

#[inline]
pub fn crc32_byte(mut crc: u32, b: u8) -> u32 {
    crc ^= b as u32;
    for _ in 0..8 {
        if (crc & 1) != 0 {
            crc = (crc >> 1) ^ 0xEDB8_8320;
        } else {
            crc >>= 1;
        }
    }
    crc
}

pub fn run_bench(iterations: i64) -> (usize, i64, u32) {
    let mut snaps = Vec::new();
    let mut odr: u32 = 0;
    let mut crc: u32 = 0xFFFF_FFFF;
    let mut total_bits: i64 = 0;

    for i in 0..iterations {
        let pin = (i % 16) as u32;
        if i % 3 == 0 {
            odr = set_bit(odr, pin);
        } else if i % 3 == 1 {
            odr = tog_bit(odr, pin);
        } else {
            odr = clr_bit(odr, pin);
        }
        crc = crc32_byte(crc, (odr & 0xFF) as u8);
        total_bits += popcount32(odr) as i64;
        if i % 1000 == 0 {
            snaps.push(RegSnapshot {
                odr,
                idr: odr ^ 0xA5A5,
                crc: crc ^ 0xFFFF_FFFF,
            });
        }
    }
    (snaps.len(), total_bits, crc ^ 0xFFFF_FFFF)
}

fn main() {
    let iterations = 500_000;
    let (snaps, total_bits, final_crc) = run_bench(iterations);
    println!(
        "assembly-and-c-embedded [Rust]  iters={} snaps={} total_bits={} crc32={}",
        iterations, snaps, total_bits, final_crc
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitops_and_crc32_deterministic() {
        assert_eq!(set_bit(0, 3), 8);
        assert_eq!(clr_bit(0xFF, 0), 0xFE);
        assert_eq!(tog_bit(0b1010, 1), 0b1000);
        assert_eq!(popcount32(0xF0F0), 8);
        let (snaps, bits, crc) = run_bench(10_000);
        assert_eq!(snaps, 10);
        assert!(bits > 0 && crc != 0);
    }
}
