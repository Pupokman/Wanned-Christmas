// Modeless Win32 host. WM_PAINT never mutates the main overlay.
use super::*;
use crate::ui::{Action, Editor, H, W};
use std::cell::RefCell;
thread_local! {static UI:RefCell<Option<Editor>>=const{RefCell::new(None)};}
const EDITOR_CLASS: &str = "WannedChristmas.Editor";
pub const DISMISS: u32 = WM_APP + 12;
const TICK: usize = 91;
unsafe fn coords(hwnd: HWND, l: isize) -> (i32, i32) {
    let mut r = zeroed();
    GetClientRect(hwnd, &mut r);
    (
        (l as i16 as i32) * W / r.right.max(1),
        ((l >> 16) as i16 as i32) * H / r.bottom.max(1),
    )
}
unsafe extern "system" fn editor_proc(hw: HWND, m: u32, w: usize, l: isize) -> isize {
    match m {
        WM_CLOSE => {
            PostMessageW(hw, DISMISS, 0, 0);
            0
        }
        WM_ERASEBKGND => 1,
        WM_SETCURSOR if l as u16 == HTCLIENT as u16 => {
            let mut p = point();
            ScreenToClient(hw, &mut p);
            let (x, y) = coords(hw, ((p.y as isize) << 16) | (p.x as u16 as isize));
            let hand = UI.with_borrow(|u| u.as_ref().is_some_and(|e| e.at(x, y).is_some()));
            SetCursor(LoadCursorW(
                null_mut(),
                if hand { IDC_HAND } else { IDC_ARROW },
            ));
            1
        }
        WM_SIZE => {
            if w == SIZE_MINIMIZED as usize {
                KillTimer(hw, TICK);
            } else {
                SetTimer(hw, TICK, 90, None);
                InvalidateRect(hw, null(), 0);
            }
            0
        }
        WM_DPICHANGED => {
            let r = *(l as *const RECT);
            SetWindowPos(
                hw,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            0
        }
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hw, &mut paint);
            let mut r = zeroed();
            GetClientRect(hw, &mut r);
            let mut b: BITMAPINFO = zeroed();
            b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
            b.bmiHeader.biWidth = W;
            b.bmiHeader.biHeight = -H;
            b.bmiHeader.biPlanes = 1;
            b.bmiHeader.biBitCount = 32;
            if r.right != W || r.bottom != H {
                SetStretchBltMode(dc, HALFTONE);
                SetBrushOrgEx(dc, 0, 0, null_mut());
            }
            UI.with_borrow(|u| {
                if let Some(e) = u {
                    StretchDIBits(
                        dc,
                        0,
                        0,
                        r.right,
                        r.bottom,
                        0,
                        0,
                        W,
                        H,
                        e.image().p.as_ptr().cast(),
                        &b,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
                }
            });
            EndPaint(hw, &paint);
            0
        }
        _ => DefWindowProcW(hw, m, w, l),
    }
}
pub struct Panel {
    pub hw: HWND,
    draft: Option<(fn(&mut Cfg, i32), i32)>,
    last: Instant,
}
impl Panel {
    pub fn new() -> Self {
        Self {
            hw: null_mut(),
            draft: None,
            last: Instant::now(),
        }
    }
    pub unsafe fn open(&mut self, c: &Cfg, paused: bool, stats: &str, now: f32) {
        if !self.hw.is_null() {
            ShowWindow(self.hw, SW_RESTORE);
            self.front();
            SetForegroundWindow(self.hw);
            return;
        }
        let cls = wide(EDITOR_CLASS);
        let mut wc: WNDCLASSW = zeroed();
        wc.hInstance = GetModuleHandleW(null());
        wc.lpszClassName = cls.as_ptr();
        wc.lpfnWndProc = Some(editor_proc);
        wc.hIcon = LoadIconW(wc.hInstance, 1usize as _);
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        RegisterClassW(&wc);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as _;
        GetMonitorInfoW(MonitorFromPoint(point(), MONITOR_DEFAULTTOPRIMARY), &mut mi);
        let r = mi.rcWork;
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut bounds: RECT = zeroed();
        AdjustWindowRectEx(&mut bounds, style, 0, WS_EX_TOPMOST);
        let (dw, dh) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let scale = (GetDpiForSystem() as f32 / 96.)
            .min((w - dw - 12) as f32 / W as f32)
            .min((h - dh - 12) as f32 / H as f32)
            .max(0.35);
        let (a, b) = (
            (W as f32 * scale) as i32 + dw,
            (H as f32 * scale) as i32 + dh,
        );
        let hw = CreateWindowExW(
            WS_EX_TOPMOST,
            cls.as_ptr(),
            wide(tr("Wanned Christmas   ·   Настройки")).as_ptr(),
            style,
            r.left + (w - a) / 2,
            r.top + (h - b) / 2,
            a,
            b,
            null_mut(),
            null_mut(),
            wc.hInstance,
            null(),
        );
        if hw.is_null() {
            warning("Не удалось открыть настройки. Доступно меню по правой кнопке на значке W.");
            return;
        }
        self.hw = hw;
        UI.with_borrow_mut(|u| *u = Some(Editor::new()));
        self.last = Instant::now();
        self.layout(c, paused, stats, now);
        ShowWindow(hw, SW_SHOWNORMAL);
        SetForegroundWindow(hw);
        SetTimer(hw, TICK, 90, None);
    }
    pub unsafe fn front(&self) {
        if !self.hw.is_null() && IsIconic(self.hw) == 0 {
            SetWindowPos(
                self.hw,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
            );
        }
    }
    pub unsafe fn close(&mut self) {
        if self.hw.is_null() {
            return;
        }
        self.draft = None;
        KillTimer(self.hw, TICK);
        DestroyWindow(self.hw);
        self.hw = null_mut();
        UI.with_borrow_mut(|u| *u = None);
    }
    pub unsafe fn layout(&self, c: &Cfg, paused: bool, stats: &str, t: f32) {
        if self.hw.is_null() {
            return;
        }
        let auto = autorun(false);
        let n = screens().len() as i32;
        UI.with_borrow_mut(|u| {
            if let Some(e) = u {
                e.layout(c, paused, auto, n, stats, t)
            }
        });
        InvalidateRect(self.hw, null(), 0);
    }
    pub unsafe fn input(
        &mut self,
        m: &MSG,
        c: &Cfg,
        paused: bool,
        stats: &str,
        t: f32,
    ) -> Option<Cmd> {
        let hw = self.hw;
        if hw.is_null() || m.hwnd != hw {
            return None;
        }
        let mut fake = c.clone();
        if let Some((f, v)) = self.draft {
            f(&mut fake, v)
        }
        let action = match m.message {
            DISMISS => Some(Action::Close),
            WM_TIMER if m.wParam == TICK => {
                let dt = self.last.elapsed().as_secs_f32().min(0.25);
                self.last = Instant::now();
                if IsIconic(hw) == 0 {
                    let changed = fake.countdown != 0
                        && UI.with_borrow_mut(|u| {
                            u.as_mut().is_some_and(|e| e.refresh_clock(&fake))
                        });
                    if !changed && fake.snow == 0 && !fake.moving_lights() {
                        return None;
                    }
                    UI.with_borrow_mut(|u| {
                        if let Some(e) = u {
                            e.animate(&fake, t, dt)
                        }
                    });
                    let mut r = zeroed();
                    GetClientRect(hw, &mut r);
                    let clip = RECT {
                        left: 20 * r.right / W,
                        top: 88 * r.bottom / H,
                        right: 416 * r.right / W,
                        bottom: 546 * r.bottom / H,
                    };
                    InvalidateRect(hw, &clip, 0);
                }
                return None;
            }
            WM_KEYDOWN => match m.wParam as u16 {
                VK_ESCAPE => Some(match UI.with_borrow(|u| u.as_ref().unwrap().tab) {
                    6 | 9 | 10 => Action::Tab(3),
                    12 => Action::Group(0),
                    7 | 8 | 11 => Action::Tab(1),
                    _ => Action::Close,
                }),
                key @ (VK_LEFT | VK_RIGHT | VK_HOME | VK_END) if self.draft.is_none() => {
                    let step = match key {
                        VK_LEFT => -1,
                        VK_RIGHT => 1,
                        VK_HOME => -2,
                        _ => 2,
                    };
                    UI.with_borrow(|u| u.as_ref().unwrap().adjust(step))
                }
                VK_TAB => {
                    let reverse = GetKeyState(VK_SHIFT as i32) < 0;
                    UI.with_borrow_mut(|u| u.as_mut().unwrap().focus(reverse));
                    self.layout(c, paused, stats, t);
                    return None;
                }
                VK_SPACE | VK_RETURN => UI.with_borrow_mut(|u| {
                    let e = u.as_mut().unwrap();
                    e.selected.map(|k| e.pick(k, None))
                }),
                _ => None,
            },
            WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP => {
                let (x, y) = coords(hw, m.lParam);
                if m.message == WM_LBUTTONDOWN {
                    let a = UI.with_borrow_mut(|u| {
                        let e = u.as_mut().unwrap();
                        e.selected = None;
                        e.at(x, y).map(|k| e.pick(k, Some(x)))
                    });
                    if UI.with_borrow(|u| u.as_ref().unwrap().dragging.is_some()) {
                        SetCapture(hw);
                        UI.with_borrow_mut(|u| {
                            let e = u.as_mut().unwrap();
                            e.selected = e.dragging
                        });
                        if let Some(Action::Set(f, v)) = a {
                            self.draft = Some((f, v));
                            f(&mut fake, v);
                            self.layout(&fake, paused, stats, t);
                        }
                        return None;
                    }
                    a
                } else if self.draft.is_some() {
                    let a = UI.with_borrow_mut(|u| {
                        let e = u.as_mut().unwrap();
                        e.dragging.map(|k| e.pick(k, Some(x)))
                    });
                    if m.message == WM_LBUTTONUP || m.wParam & 1 == 0 || GetCapture() != hw {
                        UI.with_borrow_mut(|u| u.as_mut().unwrap().dragging = None);
                        self.draft = None;
                        ReleaseCapture();
                        a
                    } else {
                        if let Some(Action::Set(f, v)) = a {
                            if self.draft.map(|(_, n)| n) != Some(v) {
                                self.draft = Some((f, v));
                                f(&mut fake, v);
                                self.layout(&fake, paused, stats, t);
                            }
                        }
                        return None;
                    }
                } else {
                    None
                }
            }
            _ => {
                TranslateMessage(m);
                DispatchMessageW(m);
                return None;
            }
        };
        match action? {
            Action::Id(n) => Some(Cmd::Id(n)),
            Action::Set(f, v) => Some(Cmd::Set(f, v)),
            Action::Close => {
                self.close();
                None
            }
            a => {
                UI.with_borrow_mut(|u| {
                    let e = u.as_mut().unwrap();
                    e.selected = None;
                    match a {
                        Action::Tab(i) => {
                            if i == 7 && c.sides & (1 << e.side) == 0 {
                                e.side = c.sides.trailing_zeros() as i32;
                            }
                            e.tab = i
                        }
                        Action::SampleBar => e.sample_bar = !e.sample_bar,
                        Action::Side(i) => e.side = i,
                        Action::Group(i) => {
                            e.tab = 2;
                            e.group = i
                        }
                        _ => {}
                    }
                });
                self.layout(c, paused, stats, t);
                None
            }
        }
    }
}
