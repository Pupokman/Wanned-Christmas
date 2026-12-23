// Screen coordinates are physical pixels in a per-monitor DPI aware process.
pub type Bounds = [i32; 4];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    pub edge: usize, // left, top, right, bottom
    pub thickness: i32,
    pub visible: bool,
}

pub fn measure(screen: Bounds, bar: Bounds, shown: bool) -> Option<Bar> {
    let [l, t, r, b] = screen;
    let [x, y, u, v] = bar;
    if u <= x || v <= y {
        return None;
    }
    let horizontal = u - x >= v - y;
    let (edge, thickness, overlap, extent) = if horizontal {
        if u.min(r) - x.max(l) < (r - l) / 2 {
            return None;
        }
        (
            if (y + v) < (t + b) { 1 } else { 3 },
            v - y,
            v.min(b) - y.max(t),
            b - t,
        )
    } else {
        if v.min(b) - y.max(t) < (b - t) / 2 {
            return None;
        }
        (
            if (x + u) < (l + r) { 0 } else { 2 },
            u - x,
            u.min(r) - x.max(l),
            r - l,
        )
    };
    if overlap < 0 || thickness >= extent / 2 || (bar[edge] - screen[edge]).abs() > thickness + 4 {
        return None;
    }
    // A hidden auto-hide bar often leaves a 1–3 pixel activation strip.
    Some(Bar {
        edge,
        thickness,
        visible: shown && overlap > 3 && overlap * 2 >= thickness,
    })
}
pub fn area(screen: Bounds, mode: i32, reserve: i32, detected: Option<Bar>) -> Bounds {
    let mut out = screen;
    let fallback = Bar {
        edge: 3,
        thickness: 48,
        visible: false,
    };
    let bar = detected.unwrap_or(fallback);
    if mode == 1 || (mode == 0 && !bar.visible) {
        return out;
    }
    let px = if mode == 2 && reserve != 0 {
        reserve
    } else if mode == 2 && bar.thickness <= 3 {
        48
    } else {
        bar.thickness
    };
    let axis = bar.edge % 2;
    let px = px.min(screen[axis + 2] - screen[axis] - 1).max(0);
    out[bar.edge] += if bar.edge < 2 { px } else { -px };
    out
}
