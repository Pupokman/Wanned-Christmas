use crate::locale::{self, tr};
#[path = "panel.rs"]
mod panel;
const SETTINGS: u32 = WM_APP + 10;
use crate::{
    art::{self, Art, Img},
    config::Cfg,
    gpu,
    weather::Weather,
};
use std::{
    fs,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{
        Com::*,
        LibraryLoader::GetModuleHandleW,
        ProcessStatus::*,
        Registry::*,
        SystemInformation::GetLocalTime,
        Threading::{CreateMutexW, GetActiveProcessorCount, GetCurrentProcess, GetProcessTimes},
    },
    UI::{
        Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*,
        WindowsAndMessaging::*,
    },
};
const NAME: &str = "Wanned Christmas";
const CLASS: &str = "WannedChristmas.Overlay.1";
const TRAY: u32 = WM_APP + 1;
const MENU: u32 = WM_APP + 2;
const RESET: u32 = WM_APP + 3;
const EXIT: u32 = WM_APP + 4;
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("WannedChristmas")
}
fn warning(s: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(tr(s)).as_ptr(),
            wide(NAME).as_ptr(),
            MB_OK | MB_ICONWARNING | MB_TOPMOST,
        );
    }
}
fn save(c: &Cfg) {
    let p = data();
    let tmp = p.join("settings.tmp");
    if fs::create_dir_all(&p)
        .and_then(|_| fs::write(&tmp, c.encode()))
        .and_then(|_| fs::rename(tmp, p.join("settings.ini")))
        .is_err()
    {
        warning("Не удалось сохранить настройки в LocalAppData.")
    }
}
unsafe fn autorun(toggle: bool) -> bool {
    let key = wide(RUN);
    let name = wide("WannedChristmas");
    let mut b = [0u16; 2048];
    let mut len = 4096;
    let Ok(p) = std::env::current_exe() else {
        return false;
    };
    let cmd = wide(&format!("\"{}\" --tray", p.display()));
    let active = RegGetValueW(
        HKEY_CURRENT_USER,
        key.as_ptr(),
        name.as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        b.as_mut_ptr().cast(),
        &mut len,
    ) == 0
        && b.get(..len as usize / 2) == Some(cmd.as_slice());
    if toggle {
        let err = if active {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr())
        } else if cmd.len() > 260 {
            warning("Слишком длинный путь к EXE для автозапуска.");
            return false;
        } else {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            )
        };
        if err != 0 {
            warning(&if locale::ru() {
                format!("Не удалось изменить автозапуск. Код Windows {err}")
            } else {
                format!("Could not change startup settings. Windows error {err}")
            });
            return active;
        }
        return !active;
    }
    active
}
unsafe fn wallpaper(id: u32, owner: HWND) {
    let dir = data();
    let _ = fs::create_dir_all(&dir);
    let prev = dir.join("previous.txt");
    let mut file = [0u16; 2048];
    let mut of: OPENFILENAMEW = zeroed();
    let filter = wide(if locale::ru() {
        "Фотографии\0*.jpg;*.jpeg;*.bmp;*.png\0\0"
    } else {
        "Pictures\0*.jpg;*.jpeg;*.bmp;*.png\0\0"
    });
    let path = match id {
        61 => {
            let p = dir.join("Сахалин.jpg");
            if fs::write(&p, include_bytes!("../assets/bay.jpg")).is_err() {
                warning("Не удалось записать обои.");
                return;
            }
            p.to_string_lossy().into_owned()
        }
        62 => {
            of.lStructSize = size_of::<OPENFILENAMEW>() as u32;
            of.hwndOwner = owner;
            of.lpstrFile = file.as_mut_ptr();
            of.nMaxFile = 2048;
            of.lpstrFilter = filter.as_ptr();
            of.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR;
            if GetOpenFileNameW(&mut of) == 0 {
                return;
            }
            String::from_utf16_lossy(&file[..file.iter().position(|x| *x == 0).unwrap_or(2048)])
        }
        _ => {
            let Ok(s) = fs::read_to_string(&prev) else {
                warning("Нет сохранённых обоев.");
                return;
            };
            s
        }
    };
    if id != 63 && !prev.exists() {
        let mut old = [0u16; 2048];
        if SystemParametersInfoW(SPI_GETDESKWALLPAPER, 2048, old.as_mut_ptr().cast(), 0) == 0
            || fs::write(
                &prev,
                String::from_utf16_lossy(&old[..old.iter().position(|x| *x == 0).unwrap_or(2048)]),
            )
            .is_err()
        {
            warning("Не удалось запомнить текущий фон. Обои не изменены.");
            return;
        }
    }
    if SystemParametersInfoW(
        SPI_SETDESKWALLPAPER,
        0,
        wide(&path).as_mut_ptr().cast(),
        SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
    ) == 0
    {
        warning("Windows не удалось изменить обои.")
    } else if id == 63 {
        let _ = fs::remove_file(prev);
    }
}
unsafe fn icon(owner: HWND, op: u32) {
    let mut a: NOTIFYICONDATAW = zeroed();
    a.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    a.hWnd = owner;
    a.uID = 1;
    a.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    a.uCallbackMessage = TRAY;
    a.hIcon = LoadIconW(GetModuleHandleW(null()), 1usize as _);
    if a.hIcon.is_null() {
        a.hIcon = LoadIconW(null_mut(), IDI_APPLICATION)
    }
    let title = wide("Wanned Christmas  ·  Ctrl+Alt+F10");
    a.szTip[..title.len()].copy_from_slice(&title);
    Shell_NotifyIconW(op, &a);
}
unsafe extern "system" fn proc(hwnd: HWND, m: u32, w: usize, l: isize) -> isize {
    // Post to the main pump. No mutable application state across re-entrant Win32 calls.
    match m {
        WM_NCHITTEST if GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT != 0 => {
            return HTTRANSPARENT as i32 as isize
        }
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as _,
        WM_CLOSE => {
            PostMessageW(hwnd, EXIT, 0, 0);
            return 0;
        }
        WM_DISPLAYCHANGE => {
            if GetWindowLongPtrW(hwnd, GWLP_USERDATA) == 1 {
                PostMessageW(hwnd, RESET, 0, 0);
            }
        }
        WM_HOTKEY => {
            PostMessageW(hwnd, SETTINGS, 0, 0);
            return 0;
        }
        TRAY => {
            if matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP) {
                PostMessageW(
                    hwnd,
                    if l as u32 == WM_LBUTTONUP {
                        SETTINGS
                    } else {
                        MENU
                    },
                    0,
                    0,
                );
            }
            return 0;
        }
        WM_SETCURSOR => {
            if GetWindowLongPtrW(hwnd, GWLP_USERDATA) == 2 {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
        }
        _ => {
            if m >= 0xc000
                && GetWindowLongPtrW(hwnd, GWLP_USERDATA) == 1
                && m == RegisterWindowMessageW(wide("TaskbarCreated").as_ptr())
            {
                icon(hwnd, NIM_ADD);
            }
        }
    }
    DefWindowProcW(hwnd, m, w, l)
}
unsafe fn window(flags: u32, x: i32, y: i32, w: i32, h: i32) -> HWND {
    CreateWindowExW(
        WS_EX_TOOLWINDOW | flags,
        wide(CLASS).as_ptr(),
        wide(NAME).as_ptr(),
        WS_POPUP,
        x,
        y,
        w,
        h,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    )
}
unsafe fn point() -> POINT {
    let mut p = zeroed();
    GetCursorPos(&mut p);
    p
}
unsafe fn place(hwnd: HWND, x: i32, y: i32) {
    SetWindowPos(
        hwnd,
        null_mut(),
        x,
        y,
        0,
        0,
        SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
    );
}
unsafe extern "system" fn enum_display(_: HMONITOR, _: HDC, r: *mut RECT, d: LPARAM) -> BOOL {
    let v = &mut *(d as *mut Vec<RECT>);
    if (*r).left == 0 && (*r).top == 0 {
        v.insert(0, *r)
    } else {
        v.push(*r)
    }
    1
}
unsafe fn screens() -> Vec<RECT> {
    let mut v = Vec::new();
    EnumDisplayMonitors(
        null_mut(),
        null(),
        Some(enum_display),
        &mut v as *mut _ as isize,
    );
    if v.is_empty() {
        v.push(RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        })
    }
    v
}
struct Layer {
    hw: HWND,
    dc: HDC,
    old: HGDIOBJ,
    bmp: HBITMAP,
    ptr: *mut u32,
    w: i32,
    h: i32,
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hw);
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
impl Layer {
    unsafe fn new(w: i32, h: i32, x: i32, y: i32, interactive: bool, bottom: bool) -> Self {
        let hw = window(
            WS_EX_NOACTIVATE
                | WS_EX_LAYERED
                | if interactive { 0 } else { WS_EX_TRANSPARENT }
                | if bottom { 0 } else { WS_EX_TOPMOST },
            x,
            y,
            w,
            h,
        );
        if interactive {
            SetWindowLongPtrW(hw, GWLP_USERDATA, 2);
        }
        let dc = CreateCompatibleDC(null_mut());
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut ptr = null_mut();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
        if ptr.is_null() || hw.is_null() || dc.is_null() {
            warning("Windows не удалось выделить ресурсы для оформления.");
            std::process::exit(1)
        }
        let old = SelectObject(dc, bmp);
        Self {
            hw,
            dc,
            old,
            bmp,
            ptr: ptr.cast(),
            w,
            h,
        }
    }
    unsafe fn paint(&self, img: &Img) {
        assert_eq!(img.p.len(), (self.w * self.h) as usize);
        std::ptr::copy_nonoverlapping(img.p.as_ptr(), self.ptr, img.p.len());
        self.push()
    }
    unsafe fn push(&self) {
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as _,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as _,
        };
        UpdateLayeredWindow(
            self.hw,
            null_mut(),
            null(),
            &SIZE {
                cx: self.w,
                cy: self.h,
            },
            self.dc,
            &POINT { x: 0, y: 0 },
            0,
            &blend,
            ULW_ALPHA,
        );
    }
    unsafe fn show(&self, bottom: bool) {
        SetWindowPos(
            self.hw,
            if bottom { HWND_BOTTOM } else { HWND_TOPMOST },
            0,
            0,
            0,
            0,
            SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
        );
    }
    unsafe fn fixed(img: &Img, x: i32, y: i32) -> Self {
        let layer = Self::new(img.w, img.h, x, y, false, false);
        layer.paint(img);
        layer.show(false);
        layer
    }
}
struct Decor {
    art: Art,
    win: Layer,
    tree: bool,
}
impl Decor {
    unsafe fn new(art: Art, x: i32, y: i32, tree: bool, c: &Cfg) -> Self {
        let (w, h) = (art.base.w, art.base.h);
        let bottom = tree && c.desktop == 1;
        let win = Layer::new(w, h, x, y, tree && c.locked == 0, bottom);
        let mut d = Self { win, art, tree };
        d.render(c, 0.);
        d.win.show(bottom);
        d
    }
    unsafe fn render(&mut self, c: &Cfg, t: f32) {
        // CreateDIBSection owns a top-down 32-bit DIB. Paint directly into
        // its pixels, exclusively borrowed for this call on the UI thread.
        let layer = &mut self.win;
        GdiFlush();
        let pixels = std::slice::from_raw_parts_mut(layer.ptr, (layer.w * layer.h) as usize);
        self.art.paint(
            &mut Img {
                w: layer.w,
                h: layer.h,
                p: pixels,
            },
            c,
            t,
            self.tree,
        );
        layer.push()
    }
}
struct GpuWindow {
    scene: Option<gpu::Scene>,
    hw: HWND,
}
impl Drop for GpuWindow {
    fn drop(&mut self) {
        self.scene.take();
        unsafe {
            DestroyWindow(self.hw);
        }
    }
}
struct Snow {
    weather: Weather,
    gpu: Option<GpuWindow>,
    small: Vec<Layer>,
    sparse_textures: Vec<Img>,
    ox: i32,
    oy: i32,
    w: i32,
    h: i32,
}
impl Snow {
    unsafe fn new(c: &Cfg, r: RECT, soft: bool) -> Self {
        Self::build(c, r, soft, None)
    }
    unsafe fn build(c: &Cfg, r: RECT, soft: bool, previous: Option<Weather>) -> Self {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let m = c.margin.min(h - 1);
        let mut imgs = crate::flakes::sprites(c);
        let mut sparse_textures = vec![];
        let mut gpu = None;
        let mut small = vec![];
        let mut weather = previous
            .filter(|w| {
                w.drops.len() == c.count as usize
                    || ((soft || c.compat != 0) && w.drops.len() == 48)
            })
            .unwrap_or_else(|| Weather::new(c.count, w, h - m));
        weather.reset_sprites(c);
        if !soft && c.compat == 0 {
            let hw = window(
                WS_EX_NOACTIVATE
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_LAYERED
                    | WS_EX_NOREDIRECTIONBITMAP,
                r.left,
                r.top + m,
                w,
                h - m,
            );
            if !hw.is_null() {
                if SetLayeredWindowAttributes(hw, 0, 255, LWA_ALPHA) != 0 {
                    if let Ok(scene) = gpu::Scene::new(hw, &imgs, &weather) {
                        if scene.update(&weather).is_ok() {
                            ShowWindow(hw, SW_SHOWNOACTIVATE);
                            gpu = Some(GpuWindow {
                                scene: Some(scene),
                                hw,
                            });
                        }
                    }
                }
                if gpu.is_none() {
                    DestroyWindow(hw);
                }
            }
        }
        if gpu.is_none() {
            weather.drops.truncate(48);
            weather.reset_sprites(c);
            let sparse = weather.drops.len() < c.active_shapes().count_ones() as usize;
            if sparse {
                // A compatibility window keeps its size when swapping designs.
                let dim = imgs.iter().map(|a| a.w).max().unwrap();
                for img in &mut imgs {
                    let mut padded = Img::new(dim, dim);
                    let start = (dim - img.w) / 2;
                    for (y, row) in img.p.chunks_exact(img.w as usize).enumerate() {
                        let offset = ((start + y as i32) * dim + start) as usize;
                        padded.p[offset..offset + row.len()].copy_from_slice(row);
                    }
                    *img = padded;
                }
            }
            for (i, s) in weather.drops.iter().enumerate() {
                let a = &imgs[i % imgs.len()];
                let layer = Layer::new(
                    a.w,
                    a.h,
                    r.left + s.x as i32,
                    r.top + m + s.y as i32,
                    false,
                    false,
                );
                if c.size_mode == 2 {
                    layer.paint(&crate::flakes::sized(a, s.px));
                } else {
                    layer.paint(a);
                }
                // The first batch positions and clips the windows before showing them.
                small.push(layer)
            }
            if sparse || c.size_mode == 2 {
                sparse_textures = imgs;
            }
        }
        Self {
            weather,
            gpu,
            small,
            sparse_textures,
            ox: r.left,
            oy: r.top + m,
            w,
            h: h - m,
        }
    }
    unsafe fn restyle(&mut self, c: &Cfg, r: RECT, soft: bool) {
        if let Some(scene) = self.gpu.as_mut().and_then(|g| g.scene.as_mut()) {
            self.weather.reset_sprites(c);
            if scene
                .restyle(&crate::flakes::sprites(c), &self.weather)
                .is_ok()
            {
                return;
            }
        }
        // In compatibility mode the bitmaps can change dimensions.
        let previous = std::mem::replace(&mut self.weather, Weather::new(0, 1, 1));
        *self = Self::build(c, r, soft, Some(previous));
    }
    unsafe fn tick(&mut self, c: &Cfg, dt: f32) -> bool {
        self.weather.step(c, dt, self.w, self.h);
        if let Some(g) = &self.gpu {
            return g.scene.as_ref().unwrap().update(&self.weather).is_ok();
        }
        for &(i, tex) in &self.weather.changes {
            let src = &self.sparse_textures[tex % self.sparse_textures.len()];
            if c.size_mode == 2 {
                self.small[i].paint(&crate::flakes::sized(src, self.weather.drops[i].px));
            } else {
                self.small[i].paint(src);
            }
        }
        let mut batch = BeginDeferWindowPos(self.small.len() as i32);
        for (lay, f) in self.small.iter().zip(&self.weather.drops) {
            let (x, y) = (self.ox + f.x as i32, self.oy + f.y as i32);
            let hide = x < self.ox
                || y < self.oy
                || x + if f.px > 0 { f.px } else { lay.w } > self.ox + self.w
                || y + if f.px > 0 { f.px } else { lay.h } > self.oy + self.h;
            if batch.is_null() {
                break;
            }
            batch = DeferWindowPos(
                batch,
                lay.hw,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOACTIVATE
                    | SWP_NOSIZE
                    | SWP_NOZORDER
                    | if hide { SWP_HIDEWINDOW } else { SWP_SHOWWINDOW },
            );
        }
        if !batch.is_null() {
            EndDeferWindowPos(batch);
        }
        true
    }
}
#[derive(Copy, Clone)]
struct Menu(HMENU);
impl Menu {
    unsafe fn item(self, id: u32, name: &str, on: bool) {
        AppendMenuW(
            self.0,
            if on { MF_CHECKED } else { 0 },
            id as usize,
            wide(tr(name)).as_ptr(),
        );
    }
    unsafe fn sep(self) {
        AppendMenuW(self.0, MF_SEPARATOR, 0, null());
    }
    unsafe fn sub(self, name: &str) -> Self {
        let m = CreatePopupMenu();
        AppendMenuW(self.0, MF_POPUP, m as _, wide(tr(name)).as_ptr());
        Menu(m)
    }
}
#[derive(Copy, Clone)]
enum Cmd {
    Id(u32),
    Set(fn(&mut Cfg, i32), i32),
}
// Accounting is sampled only when opening/closing the menu.
struct Sample(Instant, u64);
impl Sample {
    unsafe fn now() -> Self {
        let (mut a, mut b, mut k, mut u) = (zeroed(), zeroed(), zeroed(), zeroed());
        let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) + t.dwLowDateTime as u64;
        GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut k, &mut u);
        Self(Instant::now(), ticks(k) + ticks(u))
    }
    unsafe fn describe(&self) -> String {
        let new = Self::now();
        let dt = (new.0 - self.0).as_secs_f64();
        let mut m: PROCESS_MEMORY_COUNTERS = zeroed();
        m.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        let ok = K32GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut m,
            size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        );
        let mem = if ok != 0 {
            if locale::ru() {
                format!("ОЗУ {:.1} МиБ", m.WorkingSetSize as f64 / 1048576.)
            } else {
                format!("RAM {:.1} MiB", m.WorkingSetSize as f64 / 1048576.)
            }
        } else {
            String::new()
        };
        if dt < 3.0 {
            return if locale::ru() {
                format!("{mem} · замер ЦП от 3 с")
            } else {
                format!("{mem} · CPU sample needs 3 s")
            };
        }
        let percent = new.1.saturating_sub(self.1) as f64
            / (dt * 100000.0 * GetActiveProcessorCount(0xffff).max(1) as f64);
        if locale::ru() {
            format!("ЦП {percent:.2}% за {dt:.0} с   ·   {mem}")
        } else {
            format!("CPU {percent:.2}% over {dt:.0} s   ·   {mem}")
        }
    }
}
unsafe fn menu(owner: HWND, c: &Cfg, paused: bool, engine: &str, stats: &str) -> Cmd {
    let root = Menu(CreatePopupMenu());
    let mut acts: Vec<Cmd> = Vec::new();
    macro_rules! check {
        ($m:expr,$s:expr,$k:ident) => {{
            $m.item(100 + acts.len() as u32, $s, c.$k == 1);
            acts.push(Cmd::Set(|c, v| c.$k = v, 1 - c.$k));
        }};
    }
    macro_rules! list {
        ($m:expr,$s:expr,$k:ident,$pairs:expr) => {{
            let sub = $m.sub($s);
            for (v, name) in $pairs {
                sub.item(100 + acts.len() as u32, &name, c.$k == v);
                acts.push(Cmd::Set(|c, v| c.$k = v, v));
            }
        }};
    }
    macro_rules! labels {
        ($m:expr,$s:expr,$k:ident,$names:expr) => {
            list!(
                $m,
                $s,
                $k,
                $names.split('|').enumerate().map(|(i, s)| (i as i32, s))
            )
        };
    }
    macro_rules! nums {
        ($m:expr,$s:expr,$k:ident,$values:expr) => {
            list!($m, $s, $k, $values.into_iter().map(|i| (i, i.to_string())))
        };
    }
    macro_rules! glow{($m:expr,$mode:ident,$palette:ident,$level:ident,$speed:ident)=>{{
 labels!($m,"Режим",$mode,"Без подсветки|Постоянный свет|Волна|Дыхание|Мерцание|Через одну|Перелив цветов");
 labels!($m,"Палитра",$palette,"Разноцветная|Шампань|Ледяная|Красный и золото|Рубиновая|Бирюзовая|Белая");
 labels!($m,"Яркость",$level,"25%|50%|75%|100%");
 labels!($m,"Скорость",$speed,"Медленно|Умеренно|Быстро");}}}
    root.item(10, "Открыть настройки…", false);
    root.sep();
    root.item(
        1,
        if paused {
            "Возобновить"
        } else {
            "Пауза"
        },
        paused,
    );
    root.sep();
    check!(root, "Ёлка", tree);
    check!(root, "Гирлянда", lights);
    check!(root, "Снег", snow);
    root.sep();
    let tr = root.sub("Оформление ёлки");
    list!(
        tr,
        "Выбрать ёлку",
        model,
        [12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
            .into_iter()
            .map(|i| (
                i,
                [
                    "Подарки",
                    "Серебряная лента",
                    "Лесная ель",
                    "Плюшевая",
                    "Розовый иней",
                    "Пуансеттия",
                    "Деревянная",
                    "Леденцы",
                    "Снежная шапка",
                    "Лунная ночь",
                    "Оригами",
                    "Пряники",
                    "Бордо",
                    "Лёд и сапфир",
                    "Шампань",
                    "Северное сияние"
                ][i as usize]
            ))
    );
    check!(tr, "Случайная при запуске", shuffle);
    tr.item(2, "Увеличить    +", false);
    tr.item(3, "Уменьшить    −", false);
    nums!(
        tr,
        &if locale::ru() {
            format!("Высота · {} пкс", c.height)
        } else {
            format!("Height · {} px", c.height)
        },
        height,
        [96, 144, 200, 240, 300, 360, 450, 540, 720, 900, 1080, 1200]
    );
    tr.item(4, "Вернуть в правый нижний угол", false);
    check!(tr, "Закрепить и пропускать клики", locked);
    check!(tr, "Под обычными окнами", desktop);
    tr.sep();
    let br = tr.sub("Огоньки на ветках");
    glow!(br, branches, branch_color, branch_level, branch_speed);
    labels!(
        br,
        "Форма огней",
        tree_form,
        "Блики|Шары|Искры|Звёзды|Снежинки|Капли"
    );
    labels!(
        br,
        "Рисунок",
        tree_path,
        "Исходный|Дуги|Спираль|Зигзаг|Россыпь|Контур"
    );
    nums!(br, "Диаметр, пкс", tree_px, [0, 3, 5, 7, 9, 12, 16, 20, 24]);
    let star = tr.sub("Свечение звезды");
    glow!(star, star, star_color, star_level, star_speed);
    let gar = root.sub("Настроить гирлянду");
    labels!(
        gar,
        "Оформление",
        garland,
        "Стеклянные лампочки|Хвойные ветки|Световая бахрома|Шарики|Круглые огоньки|Звёздочки"
    );
    let sides = gar.sub("Расположение");
    for (i, name) in ["Сверху", "Снизу", "Слева", "Справа"].iter().enumerate()
    {
        sides.item(
            100 + acts.len() as u32,
            name,
            c.lights != 0 && c.sides & (1 << i) != 0,
        );
        acts.push(Cmd::Set(Cfg::toggle_side, i as i32));
    }
    sides.sep();
    for (v, name) in [
        (1, "Только сверху"),
        (3, "Верх и низ"),
        (12, "По бокам"),
        (15, "Все четыре стороны"),
    ] {
        sides.item(100 + acts.len() as u32, name, c.sides == v && c.lights != 0);
        acts.push(Cmd::Set(Cfg::set_sides, v));
    }
    labels!(gar, "Провод", wire, "Без провода|Гладкий|Пунктир|Витой");
    nums!(
        gar,
        "Провисание, пкс",
        sag,
        [0, 5, 10, 20, 30, 50, 100, 150]
    );
    labels!(gar, "Размер", bulb_size, "Мини|Обычный|Крупный|Свой");
    labels!(gar, "Расстановка", lamp_mode, "Плотность|Количество|Шаг");
    labels!(
        gar,
        "Панель задач",
        taskbar,
        "Авто|Край экрана|Всегда над панелью"
    );
    nums!(
        gar,
        "Ламп на сторону",
        lamp_count,
        [10, 25, 50, 75, 100, 150, 200, 300, 500]
    );
    nums!(
        gar,
        "Шаг ламп, пкс",
        lamp_step,
        [6, 10, 16, 20, 30, 50, 80, 120, 160]
    );
    nums!(
        gar,
        "Диаметр, пкс",
        lamp_px,
        [3, 5, 6, 8, 10, 14, 18, 24, 32]
    );
    nums!(
        gar,
        "Плотность, %",
        density,
        [25, 50, 75, 100, 125, 150, 175, 200, 225, 250]
    );
    glow!(gar, pattern, color, level, rate);
    let snow = root.sub("Снег и иней");
    let one = snow.sub("Одна форма");
    one.item(100 + acts.len() as u32, "Вернуться к смеси", c.solo == 0);
    acts.push(Cmd::Set(|s, v| s.solo = v, 0));
    for (i, name) in crate::flakes::NAMES.iter().enumerate() {
        one.item(100 + acts.len() as u32, name, c.solo == i as i32 + 1);
        acts.push(Cmd::Set(|s, v| s.solo = v, i as i32 + 1));
    }
    let mix = snow.sub("Смесь форм");
    for (name, mask) in [
        ("Все формы", crate::flakes::ALL),
        ("Кристаллы", crate::flakes::CRYSTALS),
        ("Мягкий снег", crate::flakes::SOFT),
    ] {
        mix.item(
            100 + acts.len() as u32,
            name,
            c.solo == 0 && c.shapes == mask,
        );
        acts.push(Cmd::Set(Cfg::set_mix, mask));
    }
    mix.sep();
    for (i, name) in crate::flakes::NAMES.iter().enumerate() {
        mix.item(100 + acts.len() as u32, name, c.shapes & (1 << i) != 0);
        acts.push(Cmd::Set(
            |s, v| {
                s.solo = 0;
                s.choose(v)
            },
            i as i32,
        ));
    }
    nums!(
        snow,
        "Количество снежинок",
        count,
        [12, 24, 36, 48, 72, 96, 144, 200, 250]
    );
    labels!(snow, "Размер", size_mode, "Пресеты|Точный|Случайный");
    labels!(snow, "Пресеты", size, "Мелкий|Обычный|Крупный");
    nums!(
        snow,
        "Диаметр, пкс",
        size_px,
        [4, 8, 12, 16, 20, 28, 36, 48, 64]
    );
    labels!(
        snow,
        "Скорость падения",
        speed,
        "Медленно|Обычно|Быстро|Метель|Своя"
    );
    labels!(
        snow,
        "Ветер",
        wind_mode,
        "Выкл.|Постоянный|По таймеру|Случайный"
    );
    labels!(snow, "Направление", wind_dir, "Вправо|Влево");
    nums!(
        snow,
        "Сила, пкс/с",
        wind_px,
        [10, 20, 35, 52, 80, 105, 160, 250]
    );
    nums!(
        snow,
        "Интервал, с",
        wind_every,
        [1, 3, 5, 10, 15, 30, 60, 120, 300]
    );
    list!(
        snow,
        "Непрозрачность",
        alpha,
        [
            (64, "25%"),
            (128, "50%"),
            (180, "70%"),
            (230, "90%"),
            (255, "100%")
        ]
    );
    nums!(
        snow,
        "Отступ снега сверху, пкс",
        margin,
        [0, 40, 64, 80, 100, 120, 160, 200, 300, 400]
    );
    check!(snow, "Копить сугробы внизу", drift);
    labels!(snow, "Иней в углах", frost, "Нет|Лёгкий|Густой");
    let more = root.sub("Дополнительно");
    labels!(
        more,
        "След за курсором",
        cursor,
        "Нет|Снежинки|Золотые искры|Цветные искры"
    );
    labels!(
        more,
        "Обратный отсчёт",
        countdown,
        "Выключен|Новый год|Рождество · 7 января|Рождество · 25 декабря"
    );
    labels!(
        more,
        "Положение счётчика",
        corner,
        "Слева внизу|Справа внизу|Слева вверху|Справа вверху"
    );
    labels!(
        more,
        "Стиль счётчика",
        clock_style,
        "Полярный|Янтарь|Лиловый|Компактный|Лёд|Рубин|Хвоя|Перекидной"
    );
    let wall = more.sub("Обои Windows");
    wall.item(61, "Установить «Сахалин»", false);
    wall.item(62, "Выбрать свой файл…", false);
    wall.item(63, "Вернуть прежний фон", false);
    let sys = root.sub("Производительность и экран");
    list!(
        sys,
        "Монитор",
        monitor,
        screens().iter().enumerate().map(|(i, r)| (
            i as i32,
            format!("{}  ·  {} × {}", i + 1, r.right - r.left, r.bottom - r.top)
        ))
    );
    nums!(
        sys,
        "Кадров в секунду · снег",
        fps,
        [5, 8, 10, 12, 15, 20, 24, 30, 45, 60]
    );
    nums!(
        sys,
        "Кадров в секунду · подсветка",
        refresh,
        [2, 3, 4, 6, 8, 10, 12, 15]
    );
    sys.item(5, "Экономный режим для табло", false);
    check!(sys, "Пауза при полноэкранном показе", pause_full);
    check!(sys, "Пауза при заставке", pause_saver);
    check!(sys, "Режим совместимости", compat);
    sys.item(9, "Поднять оформление поверх окон", false);
    sys.sep();
    AppendMenuW(sys.0, MF_GRAYED, 0, wide(locale::tr(engine)).as_ptr());
    AppendMenuW(sys.0, MF_GRAYED, 0, wide(stats).as_ptr());
    root.sep();
    root.item(6, "Запускать с Windows", autorun(false));
    root.item(7, "Как управлять", false);
    root.item(8, "Выход", false);
    let pt = point();
    SetForegroundWindow(owner);
    let id = TrackPopupMenu(
        root.0,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        owner,
        null(),
    ) as u32;
    PostMessageW(owner, WM_NULL, 0, 0);
    DestroyMenu(root.0);
    if id >= 100 && (id - 100) < acts.len() as u32 {
        acts.swap_remove((id - 100) as usize)
    } else {
        Cmd::Id(id)
    }
}
unsafe fn countdown(c: &Cfg, r: RECT) -> Layer {
    let card = crate::ui::countdown_card(c, crate::time_left(c.countdown));
    let w = card.w;
    let h = card.h;
    let x = if c.corner % 2 == 0 {
        r.left + 20
    } else {
        r.right - w - 20
    };
    let y = if c.corner < 2 {
        r.bottom - h - 54
    } else {
        r.top + 68
    };
    Layer::fixed(&card, x, y)
}
struct Trail {
    win: Layer,
    x: i32,
    y: i32,
    life: i32,
}
fn bounds(r: RECT) -> crate::taskbar::Bounds {
    [r.left, r.top, r.right, r.bottom]
}
unsafe fn garland_area(c: &Cfg, r: RECT) -> crate::taskbar::Bounds {
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    let screen = bounds(r);
    if c.lights == 0 || c.taskbar == 1 {
        return screen;
    }
    let primary = r.left == 0 && r.top == 0;
    let class = if primary {
        windows_sys::core::w!("Shell_TrayWnd")
    } else {
        windows_sys::core::w!("Shell_SecondaryTrayWnd")
    };
    let mut wnd = null_mut();
    let mut found = None;
    loop {
        wnd = FindWindowExW(null_mut(), wnd, class, null());
        if wnd.is_null() {
            break;
        }
        let mut rect = zeroed();
        if GetWindowRect(wnd, &mut rect) == 0 {
            continue;
        }
        let Some(mut bar) =
            crate::taskbar::measure(screen, bounds(rect), IsWindowVisible(wnd) != 0)
        else {
            continue;
        };
        if bar.visible && c.taskbar == 0 {
            let mut cloaked = 0u32;
            DwmGetWindowAttribute(
                wnd,
                DWMWA_CLOAKED as u32,
                (&mut cloaked as *mut u32).cast(),
                4,
            );
            bar.visible = cloaked == 0 && IsIconic(wnd) == 0;
            // Explorer can leave the tray window in place behind a full-screen app.
            let fg = GetForegroundWindow();
            let mut f = zeroed();
            if bar.visible
                && !fg.is_null()
                && fg != GetShellWindow()
                && fg != GetDesktopWindow()
                && GetWindowRect(fg, &mut f) != 0
                && f.left <= r.left
                && f.right >= r.right
                && f.top <= r.top
                && f.bottom >= r.bottom
            {
                let p = POINT {
                    x: (rect.left + rect.right) / 2,
                    y: (rect.top + rect.bottom) / 2,
                };
                let top = GetAncestor(WindowFromPoint(p), GA_ROOT);
                if top == fg && top != wnd {
                    bar.visible = false;
                }
            }
        }
        if found.is_none() || bar.visible {
            found = Some(bar)
        }
        if bar.visible || primary {
            break;
        }
    }
    crate::taskbar::area(screen, c.taskbar, c.reserve, found)
}
struct View {
    strand_bounds: crate::taskbar::Bounds,
    tree: Option<Decor>,
    edges: Vec<Decor>,
    snow: Option<Snow>,
    _ice: Vec<Layer>,
    bank: Option<Layer>,
    clock: Option<Layer>,
    trail: Vec<Trail>,
    phase: i32,
    mouse: (i32, i32),
    idx: usize,
}
impl View {
    unsafe fn garlands(c: &Cfg, [left, top, right, bottom]: crate::taskbar::Bounds) -> Vec<Decor> {
        let (w, h) = (right - left, bottom - top);
        art::strands(c, w, h)
            .into_iter()
            .map(|(a, x, y)| Decor::new(a, left + x, top + y, false, c))
            .collect()
    }

    unsafe fn tree(c: &Cfg, r: RECT) -> Option<Decor> {
        if c.tree == 0 {
            return None;
        }
        let (x, y, w, h) = c.geometry(r.right - r.left, r.bottom - r.top);
        let artwork = art::tree(c, w, h);
        let (dx, dy) = artwork.offset;
        Some(Decor::new(
            artwork,
            x + r.left - dx,
            y + r.top - dy,
            true,
            c,
        ))
    }
    unsafe fn new(c: &Cfg, r: RECT, soft: bool) -> Self {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let mut ice = vec![];
        let edges;
        if c.frost != 0 {
            let n = (c.frost * 132).min(w / 2).min(h / 2);
            for i in 0..4 {
                ice.push(Layer::fixed(
                    &art::frost(n, i),
                    if i % 2 == 0 { r.left } else { r.right - n },
                    if i < 2 { r.top } else { r.bottom - n },
                ));
            }
        }
        let strand_bounds = garland_area(c, r);
        edges = Self::garlands(c, strand_bounds);
        let snow = if c.snow != 0 {
            Some(Snow::new(c, r, soft))
        } else {
            None
        };
        let tree = Self::tree(c, r);
        let clock = if c.countdown > 0 {
            Some(countdown(c, r))
        } else {
            None
        };
        let mut trail = vec![];
        if c.cursor > 0 {
            for i in 0..10 {
                let mut a = crate::flakes::render(0, 5 + (i % 5) as i32, i as f32 * 0.35, 240);
                if c.cursor > 1 {
                    let col = if c.cursor == 2 {
                        0xffca4c
                    } else {
                        art::COLORS[0][i % 5]
                    };
                    for p in &mut a.p {
                        let t = *p >> 24;
                        *p = (t << 24)
                            | ((((col >> 16) * t) / 255) << 16)
                            | (((((col >> 8) & 255) * t) / 255) << 8)
                            | ((col & 255) * t / 255);
                    }
                }
                let win = Layer::new(a.w, a.h, 0, 0, false, false);
                win.paint(&a);
                trail.push(Trail {
                    win,
                    x: 0,
                    y: 0,
                    life: 0,
                });
            }
        }
        Self {
            tree,
            edges,
            strand_bounds,
            snow,
            _ice: ice,
            bank: None,
            clock,
            trail,
            phase: 0,
            mouse: (i32::MIN, i32::MIN),
            idx: 0,
        }
    }
    unsafe fn animate(&mut self, c: &Cfg, t: f32) {
        if c.branches > 1 || c.star > 1 {
            if let Some(d) = &mut self.tree {
                d.render(c, t)
            }
        }
        if c.pattern > 1 {
            for d in &mut self.edges {
                d.render(c, t)
            }
        }
    }
    unsafe fn cursor(&mut self, r: RECT) {
        let p = point();
        if self.mouse != (p.x, p.y)
            && p.x >= r.left
            && p.x < r.right
            && p.y >= r.top
            && p.y < r.bottom
        {
            let tr = &mut self.trail[self.idx];
            tr.x = p.x;
            tr.y = p.y;
            tr.life = 10;
            self.idx = (self.idx + 1) % self.trail.len();
            self.mouse = (p.x, p.y);
        }
        for t in &mut self.trail {
            if t.life > 0 {
                t.life -= 1;
                t.y += 2;
                if t.life == 0 {
                    ShowWindow(t.win.hw, SW_HIDE);
                } else {
                    place(t.win.hw, t.x, t.y);
                    if t.life == 9 {
                        t.win.show(false)
                    }
                }
            }
        }
    }
}
unsafe fn hide(c: &Cfg, r: RECT) -> bool {
    if c.pause_saver != 0 {
        let mut active = 0i32;
        SystemParametersInfoW(
            SPI_GETSCREENSAVERRUNNING,
            0,
            (&mut active as *mut i32).cast(),
            0,
        );
        if active != 0 {
            return true;
        }
    }
    if c.pause_full == 0 {
        return false;
    }
    let fg = GetForegroundWindow();
    let mut rect: RECT = zeroed();
    let mut mode = 0;
    SHQueryUserNotificationState(&mut mode);
    mode == QUNS_RUNNING_D3D_FULL_SCREEN
        || mode == QUNS_PRESENTATION_MODE
        || (!fg.is_null()
            && fg != GetShellWindow()
            && fg != GetDesktopWindow()
            && GetWindowRect(fg, &mut rect) != 0
            && rect.left <= r.left
            && rect.top <= r.top
            && rect.right >= r.right
            && rect.bottom >= r.bottom)
}
fn screen(c: &Cfg) -> RECT {
    unsafe {
        let ss = screens();
        *ss.get(c.monitor as usize).unwrap_or(&ss[0])
    }
}
unsafe fn schedule_clock(owner: HWND) {
    let mut now = zeroed();
    GetLocalTime(&mut now);
    let delay = 60000 - 1000 * now.wSecond as u32 - now.wMilliseconds as u32;
    SetTimer(owner, 6, delay + 30, None);
}
unsafe fn timers(owner: HWND, c: &Cfg, v: &Option<View>) {
    for i in 1..=7 {
        KillTimer(owner, i);
    }
    if c.pause_full != 0 || c.pause_saver != 0 {
        SetTimer(owner, 4, 1500, None);
    }
    if let Some(v) = v {
        if c.lights != 0 && c.taskbar != 1 {
            SetTimer(owner, 7, if c.taskbar == 0 { 400 } else { 1500 }, None);
        }
        if let Some(s) = &v.snow {
            let fps = if s.gpu.is_none() {
                c.fps.min(15)
            } else {
                c.fps
            };
            SetTimer(owner, 1, (1000 / fps) as u32, None);
        }
        if c.moving_lights() {
            SetTimer(owner, 2, (1000 / c.refresh) as u32, None);
        }
        if c.countdown > 0 {
            schedule_clock(owner);
        }
        if c.drift != 0 && c.snow != 0 && v.phase < 10 {
            SetTimer(owner, 3, 2000, None);
        }
        if c.cursor > 0 {
            SetTimer(owner, 5, 55, None);
        }
    }
}
unsafe fn init() -> HWND {
    let name = wide(CLASS);
    let mut wc: WNDCLASSW = zeroed();
    wc.hInstance = GetModuleHandleW(null());
    wc.lpszClassName = name.as_ptr();
    wc.lpfnWndProc = Some(proc);
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    wc.hIcon = LoadIconW(wc.hInstance, 1usize as _);
    RegisterClassW(&wc);
    let hw = window(0, 0, 0, 0, 0);
    SetWindowLongPtrW(hw, GWLP_USERDATA, 1);
    RegisterHotKey(hw, 1, MOD_ALT | MOD_CONTROL | MOD_NOREPEAT, VK_F10 as _);
    icon(hw, NIM_ADD);
    hw
}
pub unsafe fn run() {
    locale::apply(0);
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
    let mutex = CreateMutexW(null(), 0, wide("Local\\WannedChristmas.1").as_ptr());
    if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
        let mut h = null_mut();
        let class = wide(CLASS);
        loop {
            h = FindWindowExW(null_mut(), h, class.as_ptr(), null());
            if h.is_null() {
                break;
            }
            if GetWindowLongPtrW(h, GWLP_USERDATA) == 1 {
                PostMessageW(h, SETTINGS, 0, 0);
                break;
            }
        }
        return;
    }
    let owner = init();
    if owner.is_null() {
        warning("Не удалось создать окно управления.");
        return;
    }
    let mut c = Cfg::parse(&fs::read_to_string(data().join("settings.ini")).unwrap_or_default());
    locale::apply(c.lang);
    if c.shuffle == 1 {
        let mut t = zeroed();
        GetLocalTime(&mut t);
        c.model = (t.wMilliseconds as i32 + t.wSecond as i32) % 16;
    }
    let mut r = screen(&c);
    let mut hidden = hide(&c, r);
    let mut paused = false;
    let mut soft = false;
    let mut v = if hidden {
        None
    } else {
        Some(View::new(&c, r, false))
    };
    timers(owner, &c, &v);
    let mut msg: MSG = zeroed();
    let mut drag: Option<(i32, i32)> = None;
    let start = Instant::now();
    let mut last = start;

    let mut sample = Sample::now();
    let mut ui = panel::Panel::new();
    if !std::env::args_os().any(|s| s == "--tray") {
        PostMessageW(owner, SETTINGS, 0, 0);
    }
    let mut info = sample.describe();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        let mut rebuild = false;
        let mut tree_only = false;
        let tree_hw = v
            .as_ref()
            .and_then(|q| q.tree.as_ref())
            .map(|d| d.win.hw)
            .unwrap_or(null_mut());
        let over_tree = !tree_hw.is_null() && tree_hw == msg.hwnd && c.locked == 0;
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let mut pending = None;
        if !ui.hw.is_null() && msg.hwnd == ui.hw {
            if msg.message == WM_LBUTTONDOWN {
                info = sample.describe();
            }
            pending = ui.input(&msg, &c, paused, &info, start.elapsed().as_secs_f32());
            if pending.is_none() {
                continue;
            }
        }
        match msg.message {
            SETTINGS => {
                info = sample.describe();
                ui.open(&c, paused, &info, start.elapsed().as_secs_f32());
            }
            EXIT => break,
            RESET => {
                r = screen(&c);
                soft = false;
                rebuild = true;
            }
            WM_TIMER if msg.hwnd == owner => {
                if msg.wParam == 4 {
                    let auto = hide(&c, r);
                    if hidden != auto {
                        hidden = auto;
                        rebuild = true
                    }
                } else if let Some(a) = &mut v {
                    match msg.wParam {
                        1 => {
                            if let Some(s) = &mut a.snow {
                                let now = Instant::now();
                                let dt = (now - last).as_secs_f32().min(5.);
                                last = now;
                                if !s.tick(&c, dt) {
                                    soft = true;
                                    rebuild = true
                                }
                            }
                        }
                        2 => a.animate(&c, start.elapsed().as_secs_f32()),
                        3 => {
                            if c.drift == 1 && c.snow == 1 && a.phase < 10 {
                                a.phase += 1;
                                let img = art::drift(w, a.phase);
                                if let Some(l) = &a.bank {
                                    l.paint(&img)
                                } else {
                                    a.bank = Some(Layer::fixed(&img, r.left, r.bottom - 38))
                                }
                                if a.phase == 10 {
                                    KillTimer(owner, 3);
                                }
                            }
                        }
                        6 if c.countdown > 0 => {
                            let card = crate::ui::countdown_card(&c, crate::time_left(c.countdown));
                            if let Some(layer) = &a.clock {
                                layer.paint(&card);
                            }
                            schedule_clock(owner);
                        }
                        7 if c.lights != 0 && c.taskbar != 1 => {
                            let area = garland_area(&c, r);
                            if area != a.strand_bounds {
                                a.strand_bounds = area;
                                a.edges = View::garlands(&c, area);
                                ui.front();
                            }
                        }
                        5 if !a.trail.is_empty() => a.cursor(r),
                        _ => {}
                    }
                }
            }
            WM_LBUTTONDOWN if over_tree => {
                let (x, y, _, _) = c.geometry(w, h);
                let p = point();
                SetCapture(tree_hw);
                drag = Some((p.x - x, p.y - y));
            }
            WM_MOUSEMOVE if drag.is_some() && over_tree => {
                let p = point();
                let (dx, dy) = drag.unwrap();
                let (_, _, a, b) = c.geometry(w, h);
                c.x = (p.x - dx).clamp(0, w - a);
                c.y = (p.y - dy).clamp(0, h - b);
                let (dx, dy) = v.as_ref().unwrap().tree.as_ref().unwrap().art.offset;
                place(tree_hw, r.left + c.x - dx, r.top + c.y - dy);
                if msg.wParam & 1 == 0 {
                    ReleaseCapture();
                    drag = None;
                    save(&c)
                }
            }
            WM_LBUTTONUP if drag.is_some() => {
                ReleaseCapture();
                drag = None;
                save(&c)
            }
            WM_MOUSEWHEEL if over_tree && drag.is_none() => {
                let delta = (msg.wParam >> 16) as i16;
                if delta != 0 {
                    c.zoom(if delta > 0 { 24 } else { -24 }, w, h);
                    tree_only = true;
                    save(&c);
                }
            }
            m if pending.is_some() || m == MENU || (m == WM_RBUTTONUP && over_tree) => {
                if drag.take().is_some() {
                    ReleaseCapture();
                    save(&c)
                }
                let engine = match v.as_ref().and_then(|v| v.snow.as_ref()) {
                    Some(s) if s.gpu.is_some() => "Снег · DirectComposition",
                    Some(_) => "Снег · совместимость, до 48 шт. / 15 FPS",
                    _ => "Снег приостановлен",
                };
                let before = c.clone();
                match pending.unwrap_or_else(|| menu(owner, &c, paused, engine, &sample.describe()))
                {
                    Cmd::Set(f, value) => f(&mut c, value),
                    Cmd::Id(id) => match id {
                        1 => {
                            paused = !paused;
                            rebuild = true
                        }
                        2 | 3 => c.zoom(if id == 2 { 24 } else { -24 }, w, h),
                        4 => {
                            c.x = -1;
                            c.y = -1
                        }
                        5 => {
                            c.count = 24;
                            c.fps = 10;
                            c.refresh = 3;
                            c.cursor = 0;
                            c.frost = 0;
                            c.drift = 0;
                            c.sides = 1;
                            c.size = 0;
                            c.size_mode = 0;
                            c.wind_preset(1);
                            c.speed = 1;
                            c.fall_spread = 44;
                            c.alpha = 128;
                            c.pattern = 1;
                        }
                        6 => {
                            autorun(true);
                        }
                        7 => {
                            MessageBoxW(owner,wide(if locale::ru(){"ЛКМ по ёлке — перетащить. Колесо — размер.\nПКМ по ёлке или значок W в трее — меню.\nCtrl+Alt+F10 — открыть настройки.\n\nДля пропуска кликов закрепите ёлку. Снимите закрепление для редактирования.\nНастройки сохраняются автоматически."}else{"Drag the tree with the left mouse button. Scroll to resize.\nRight-click the tree or the W tray icon for options.\nCtrl+Alt+F10 opens settings.\n\nLock the tree to let clicks pass through. Unlock it to edit.\nSettings are saved automatically."}).as_ptr(),wide(NAME).as_ptr(),MB_TOPMOST|MB_OK);
                        }
                        8 => break,
                        9 => {
                            rebuild = true;
                        }
                        10 => {
                            PostMessageW(owner, SETTINGS, 0, 0);
                        }
                        61..=63 => wallpaper(id, if ui.hw.is_null() { owner } else { ui.hw }),
                        _ => {}
                    },
                }
                sample = Sample::now();
                if c != before {
                    if c.lang != before.lang {
                        locale::apply(c.lang);
                        if !ui.hw.is_null() {
                            SetWindowTextW(
                                ui.hw,
                                wide(tr("Wanned Christmas   ·   Настройки")).as_ptr(),
                            );
                        }
                        info = sample.describe();
                    }
                    if c.monitor != before.monitor {
                        r = screen(&c);
                        c.x = -1;
                        c.y = -1
                    }
                    if c.model != before.model {
                        c.shuffle = 0;
                        c.tree = 1
                    }
                    if c.height != before.height && c.x == before.x && c.y == before.y {
                        let delta = c.height - before.height;
                        c.height = before.height;
                        c.zoom(delta, w, h)
                    }
                    if c.compat != before.compat {
                        soft = false
                    }
                    save(&c);
                    let mut slow = c.clone();
                    macro_rules! copy_fields{($($key:ident),*)=>{$(slow.$key=before.$key;)*}}
                    copy_fields!(
                        fps,
                        refresh,
                        rate,
                        pattern,
                        level,
                        branches,
                        tree_form,
                        branch_level,
                        branch_speed,
                        branch_color,
                        star,
                        star_level,
                        star_speed,
                        star_color,
                        speed,
                        wind_mode,
                        wind_dir,
                        wind_px,
                        wind_every,
                        wind_min,
                        wind_max,
                        wind_turn,
                        gust_range,
                        sway,
                        fall_px,
                        fall_spread,
                        pause_full,
                        pause_saver,
                        shuffle
                    );
                    if slow == before {
                        if let Some(a) = &mut v {
                            let now = start.elapsed().as_secs_f32();
                            for d in &mut a.edges {
                                d.render(&c, now);
                            }
                            if let Some(d) = &mut a.tree {
                                d.render(&c, now);
                            }
                        }
                        timers(owner, &c, &v);
                    } else {
                        let mut only_snow = slow.clone();
                        only_snow.shapes = before.shapes;
                        only_snow.solo = before.solo;
                        only_snow.alpha = before.alpha;
                        only_snow.size = before.size;
                        only_snow.size_mode = before.size_mode;
                        only_snow.size_px = before.size_px;
                        only_snow.size_min = before.size_min;
                        only_snow.size_max = before.size_max;
                        only_snow.count = before.count;
                        only_snow.margin = before.margin;
                        let mut only_garland = slow.clone();
                        only_garland.copy_strands(&before);
                        copy_fields!(
                            model, tree, desktop, height, x, y, locked, tree_path, tree_px,
                            tree_count, tree_rows, tree_width, tree_shift
                        );
                        if slow == before {
                            tree_only = true;
                        } else if only_snow == before {
                            if let Some(s) = v.as_mut().and_then(|a| a.snow.as_mut()) {
                                if c.count != before.count || c.margin != before.margin {
                                    *s = Snow::new(&c, r, soft);
                                } else if c.snow_key() != before.snow_key() {
                                    s.restyle(&c, r, soft);
                                }
                            }
                            timers(owner, &c, &v);
                            ui.front();
                        } else if only_garland == before {
                            if let Some(a) = &mut v {
                                a.strand_bounds = garland_area(&c, r);
                                a.edges = View::garlands(&c, a.strand_bounds);
                            }
                            timers(owner, &c, &v);
                            ui.front();
                        } else {
                            rebuild = true;
                        }
                    }
                }
            }
            _ => {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if !ui.hw.is_null()
            && (pending.is_some()
                || rebuild
                || tree_only
                || msg.message == MENU
                || msg.message == WM_RBUTTONUP)
        {
            ui.layout(&c, paused, &info, start.elapsed().as_secs_f32());
        }
        if rebuild {
            if drag.take().is_some() {
                ReleaseCapture();
                save(&c);
            }
            drop(v.take());
            if !paused && !hidden {
                v = Some(View::new(&c, r, soft))
            }
            timers(owner, &c, &v);
            sample = Sample::now();
            last = Instant::now();
        } else if tree_only {
            if let Some(a) = &mut v {
                a.tree = View::tree(&c, r);
            }
            timers(owner, &c, &v);
        }
        if rebuild || tree_only {
            ui.front();
        }
    }
    ui.close();
    if drag.is_some() {
        save(&c)
    }
    drop(v);
    UnregisterHotKey(owner, 1);
    icon(owner, NIM_DELETE);
    DestroyWindow(owner);
    CloseHandle(mutex);
    CoUninitialize();
}
