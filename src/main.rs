#![cfg_attr(windows, windows_subsystem = "windows")]
mod art;
mod config;
#[cfg(windows)]
mod gpu;
mod ui;
mod weather;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    unsafe { win::run() }
}
#[cfg(not(windows))]
fn main() {
    println!("Wanned Christmas · Windows 10/11 x64")
}
fn clock(y: i32, m: i32, d: i32, h: i32, min: i32, month: i32, day: i32, label: &str) -> String {
    let days = |year: i32, mo: i32, da: i32| {
        let year = year - i32::from(mo < 3);
        365 * year + year / 4 - year / 100 + year / 400 + (153 * ((mo + 9) % 12) + 2) / 5 + da
    };
    if (m, d) == (month, day) {
        return if month == 1 && day == 1 {
            "С Новым годом!"
        } else {
            "С Рождеством!"
        }
        .into();
    }
    let total = (days(y + i32::from((m, d) > (month, day)), month, day) - days(y, m, d)) * 1440
        - h * 60
        - min;
    format!(
        "{label}   {} дн.  {:02} ч  {:02} мин",
        total / 1440,
        total % 1440 / 60,
        total % 60
    )
}
#[cfg(test)]
mod tests;
