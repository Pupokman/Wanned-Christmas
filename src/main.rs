#![cfg_attr(windows, windows_subsystem = "windows")]
mod art;
mod config;
mod flakes;
#[cfg(windows)]
mod gpu;
mod locale;
mod taskbar;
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
fn remaining(y: i32, m: i32, d: i32, h: i32, min: i32, month: i32, day: i32) -> Option<[i32; 3]> {
    let days = |year: i32, mo: i32, da: i32| {
        let year = year - i32::from(mo < 3);
        365 * year + year / 4 - year / 100 + year / 400 + (153 * ((mo + 9) % 12) + 2) / 5 + da
    };
    if (m, d) == (month, day) {
        return None;
    }
    let total = (days(y + i32::from((m, d) > (month, day)), month, day) - days(y, m, d)) * 1440
        - h * 60
        - min;
    Some([total / 1440, total % 1440 / 60, total % 60])
}
fn time_left(event: i32) -> Option<[i32; 3]> {
    let (month, day) = match event {
        2 => (1, 7),
        3 => (12, 25),
        _ => (1, 1),
    };
    #[cfg(windows)]
    {
        let mut now = unsafe { std::mem::zeroed() };
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut now) }
        remaining(
            now.wYear as _,
            now.wMonth as _,
            now.wDay as _,
            now.wHour as _,
            now.wMinute as _,
            month,
            day,
        )
    }
    #[cfg(not(windows))]
    remaining(2026, 12, 24, 6, 18, month, day)
}
#[cfg(test)]
mod tests;
