//! Turns seconds since 1970 into a date and time.

use super::Value;
use crate::diagnostics::{Error, Result};

const DAY: i64 = 86_400;
const WEEKDAYS: [&str; 7] = [
    "Kamis", "Jumat", "Sabtu", "Minggu", "Senin", "Selasa", "Rabu",
];
/// The years 1 to 9999.
const RANGE: std::ops::Range<i64> = -62_135_596_800..253_402_300_800;

pub(super) fn date(seconds: &Value) -> Result<Value> {
    let seconds = match seconds {
        Value::Int(n) => *n,
        Value::Float(n) => n.get().floor() as i64,
        other => {
            return Err(Error::type_mismatch(
                format!("date(...) memerlukan angka, bukan {}", other.type_name()),
                "Contoh: date(sannari() + 7 * 3600) untuk waktu WIB.",
            ));
        }
    };
    if !RANGE.contains(&seconds) {
        return Err(Error::limit(
            "tanggalnya di luar tahun 1 sampai 9999",
            "date(...) menerima detik sejak 1 Januari 1970.",
        ));
    }
    let (days, time) = (seconds.div_euclid(DAY), seconds.rem_euclid(DAY));
    let (year, month, day) = civil(days);
    let weekday = WEEKDAYS[days.rem_euclid(7) as usize];
    Ok(Value::named([
        ("tahun", Value::Int(year)),
        ("bulan", Value::Int(month)),
        ("tanggal", Value::Int(day)),
        ("hari", Value::text(weekday)),
        ("jam", Value::Int(time / 3600)),
        ("menit", Value::Int(time % 3600 / 60)),
        ("detik", Value::Int(time % 60)),
    ]))
}

/// Howard Hinnant's algorithm. Counting years from March puts the leap day at
/// the end of the year, and every 400 years are alike.
fn civil(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}
