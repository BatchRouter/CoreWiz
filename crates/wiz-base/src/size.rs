//! One text for a number of bytes.

const UNITS: [&str; 6] = ["kB", "MB", "GB", "TB", "PB", "EB"];

/// Writes a number of bytes with decimal units, such as "1 byte", "999 bytes",
/// "1.5 kB", "12 MB" or "2 TB".
///
/// Below 10 there is one decimal, left out when it is zero. From 10 up there
/// is none. Halves round up, and what would read as "1000 kB" reads as "1 MB".
pub fn size(bytes: u64) -> String {
    match bytes {
        1 => return "1 byte".to_owned(),
        0..1000 => return format!("{bytes} bytes"),
        _ => {}
    }
    // Whole numbers round exactly, and a u128 cannot overflow here.
    let bytes = u128::from(bytes);
    let mut divisor = 1000;
    let mut unit = 0;
    // From 999.5 of a unit, the next one is used.
    while bytes * 2 >= divisor * 1999 && unit + 1 < UNITS.len() {
        divisor *= 1000;
        unit += 1;
    }
    let unit = UNITS[unit];
    let tenths = (bytes * 10 + divisor / 2) / divisor;
    if tenths >= 100 {
        format!("{} {unit}", (bytes + divisor / 2) / divisor)
    } else if tenths % 10 == 0 {
        format!("{} {unit}", tenths / 10)
    } else {
        format!("{}.{} {unit}", tenths / 10, tenths % 10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_short_and_roll_over() {
        for (bytes, text) in [
            (0, "0 bytes"),
            (1, "1 byte"),
            (2, "2 bytes"),
            (999, "999 bytes"),
            (1_000, "1 kB"),
            (1_049, "1 kB"),
            (1_050, "1.1 kB"),
            (1_500, "1.5 kB"),
            (9_949, "9.9 kB"),
            (9_950, "10 kB"),
            (12_499, "12 kB"),
            (12_500, "13 kB"),
            (999_499, "999 kB"),
            (999_500, "1 MB"),
            (12_000_000, "12 MB"),
            (999_500_000, "1 GB"),
            (1_500_000_000, "1.5 GB"),
            (2_000_000_000_000, "2 TB"),
            (3_000_000_000_000_000, "3 PB"),
            (u64::MAX, "18 EB"),
        ] {
            assert_eq!(size(bytes), text, "{bytes}");
        }
    }
}
