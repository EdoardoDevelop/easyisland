// QR codes read from a picture: the screen or a copied image, for the OTP of a new
// Devolutions entry (the site shows it to set up two-step sign-in). Screens show
// QR codes straight and sharp, so the three finder patterns and an affine grid are
// enough: no perspective and no camera. Reed–Solomon fixes what a logo or a
// selection covers, and a code that does not check out is never returned.
//
// No crate: the decoder is small, and what it reads (a secret) never leaves memory.

use std::collections::HashSet;

/// The texts of the QR codes in an RGBA picture, each once, top-left first.
pub fn decode_rgba(width: u32, height: u32, pixels: &[u8]) -> Vec<String> {
    let (w, h) = (width as usize, height as usize);
    if w < 21 || h < 21 || pixels.len() < w * h * 4 {
        return Vec::new();
    }
    let lum: Vec<u8> = pixels
        .chunks_exact(4)
        .take(w * h)
        .map(|p| ((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000) as u8)
        .collect();
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    // Mid gray first; lighter and darker cuts for faded or grayish codes; then light on dark.
    for (cut, invert) in [(128u8, false), (96, false), (170, false), (128, true)] {
        let img = Bits { w, h, dark: lum.iter().map(|&l| (l < cut) != invert).collect() };
        for text in img.decode_all() {
            if seen.insert(text.clone()) {
                found.push(text);
            }
        }
        if !found.is_empty() {
            break;
        }
    }
    found
}

struct Bits {
    w: usize,
    h: usize,
    dark: Vec<bool>,
}

#[derive(Clone, Copy, Debug)]
struct Finder {
    x: f64,
    y: f64,
    module: f64,
    hits: u32,
}

#[derive(Clone, Copy)]
struct Pt {
    x: f64,
    y: f64,
}

impl Bits {
    fn at(&self, x: i64, y: i64) -> bool {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return false;
        }
        self.dark.get(y as usize * self.w + x as usize).copied().unwrap_or(false)
    }

    fn decode_all(&self) -> Vec<String> {
        let finders = self.finders();
        let mut out = Vec::new();
        let mut used: Vec<[usize; 3]> = Vec::new();
        let n = finders.len().min(40);
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    if used.iter().any(|u| u.contains(&i) || u.contains(&j) || u.contains(&k)) {
                        continue;
                    }
                    let tri = [finders[i], finders[j], finders[k]];
                    let (lo, hi) = tri.iter().fold((f64::MAX, 0f64), |(lo, hi), f| (lo.min(f.module), hi.max(f.module)));
                    if hi > lo * 1.5 {
                        continue;
                    }
                    if let Some(text) = self.try_triple(&tri) {
                        used.push([i, j, k]);
                        out.push(text);
                    }
                }
            }
        }
        out
    }

    /// Finder patterns (dark:light:dark:light:dark = 1:1:3:1:1 across and down), merged.
    fn finders(&self) -> Vec<Finder> {
        let mut list: Vec<Finder> = Vec::new();
        let mut runs: Vec<(usize, usize)> = Vec::new(); // (start, length), alternating, first is dark
        for y in 0..self.h {
            runs.clear();
            let row = self.dark.get(y * self.w..(y + 1) * self.w).unwrap_or(&[]);
            let mut x = 0;
            while x < row.len() && !row[x] {
                x += 1;
            }
            while x < row.len() {
                let (start, color) = (x, row[x]);
                while x < row.len() && row[x] == color {
                    x += 1;
                }
                runs.push((start, x - start));
            }
            // Dark runs sit at even indexes.
            let mut i = 0;
            while i + 4 < runs.len() {
                let s = [runs[i].1, runs[i + 1].1, runs[i + 2].1, runs[i + 3].1, runs[i + 4].1];
                if ratio_ok(&s) {
                    let total: usize = s.iter().sum();
                    let cx = runs[i + 2].0 as f64 + runs[i + 2].1 as f64 / 2.0;
                    if let Some(f) = self.confirm(cx, y, total) {
                        merge(&mut list, f);
                    }
                }
                i += 2;
            }
        }
        list.retain(|f| f.hits >= 2 || f.module < 1.5);
        list.sort_by(|a, b| b.hits.cmp(&a.hits));
        list
    }

    /// Down the column through the candidate, then across again through its center.
    fn confirm(&self, cx: f64, y: usize, total_h: usize) -> Option<Finder> {
        let (cy, total_v) = self.cross(cx as i64, y as i64, total_h, true)?;
        if (total_v as f64 - total_h as f64).abs() * 5.0 >= total_h as f64 * 2.0 {
            return None;
        }
        let (cx, total_h2) = self.cross(cx as i64, cy as i64, total_h, false)?;
        Some(Finder { x: cx, y: cy, module: (total_h2 + total_v) as f64 / 14.0, hits: 1 })
    }

    /// The five runs through (x, y), down (`vertical`) or across; the center along it and the width.
    fn cross(&self, x: i64, y: i64, expect: usize, vertical: bool) -> Option<(f64, usize)> {
        let max = expect * 2;
        let px = |i: i64| if vertical { self.at(x, i) } else { self.at(i, y) };
        let (center, len) = if vertical { (y, self.h as i64) } else { (x, self.w as i64) };
        let mut s = [0usize; 5];
        let mut i = center;
        while i >= 0 && px(i) {
            s[2] += 1;
            i -= 1;
        }
        while i >= 0 && !px(i) && s[1] <= max {
            s[1] += 1;
            i -= 1;
        }
        if i < 0 || s[1] > max {
            return None;
        }
        while i >= 0 && px(i) && s[0] <= max {
            s[0] += 1;
            i -= 1;
        }
        let mut i = center + 1;
        while i < len && px(i) {
            s[2] += 1;
            i += 1;
        }
        while i < len && !px(i) && s[3] <= max {
            s[3] += 1;
            i += 1;
        }
        if i >= len || s[3] > max {
            return None;
        }
        while i < len && px(i) && s[4] <= max {
            s[4] += 1;
            i += 1;
        }
        if !ratio_ok(&s) {
            return None;
        }
        let end_of_center = (i - s[4] as i64 - s[3] as i64) as f64;
        Some((end_of_center - s[2] as f64 / 2.0, s.iter().sum()))
    }

    /// Three finders as top-left, top-right and bottom-left of one code, then its grid.
    fn try_triple(&self, tri: &[Finder; 3]) -> Option<String> {
        for c in 0..3 {
            let tl = tri[c];
            let (p, q) = (tri[(c + 1) % 3], tri[(c + 2) % 3]);
            let (ax, ay, bx, by) = (p.x - tl.x, p.y - tl.y, q.x - tl.x, q.y - tl.y);
            let (la, lb) = (ax.hypot(ay), bx.hypot(by));
            let module = (tl.module + p.module + q.module) / 3.0;
            if la < module * 10.0 || lb < module * 10.0 || la / lb > 1.2 || lb / la > 1.2 {
                continue;
            }
            if (ax * bx + ay * by).abs() / (la * lb) > 0.15 {
                continue;
            }
            // Screen y grows downwards: top-right × bottom-left is positive.
            let (tr, bl) = if ax * by - ay * bx > 0.0 { (p, q) } else { (q, p) };
            let dim = (la + lb) / 2.0 / module + 7.0;
            let v0 = ((dim - 17.0) / 4.0).round() as i64;
            for v in [v0, v0 - 1, v0 + 1] {
                if (1..=40).contains(&v) {
                    let grid = self.sample(v as usize, Pt { x: tl.x, y: tl.y }, Pt { x: tr.x, y: tr.y }, Pt { x: bl.x, y: bl.y });
                    if let Some(text) = grid.and_then(|g| read_grid(&g, v as usize)) {
                        return Some(text);
                    }
                }
            }
        }
        None
    }

    /// The modules of a `version` code whose finder centers are tl, tr, bl.
    fn sample(&self, version: usize, tl: Pt, tr: Pt, bl: Pt) -> Option<Vec<bool>> {
        let size = 17 + 4 * version;
        let span = (size - 7) as f64;
        let (rx, ry) = ((tr.x - tl.x) / span, (tr.y - tl.y) / span);
        let (dx, dy) = ((bl.x - tl.x) / span, (bl.y - tl.y) / span);
        let mut grid = vec![false; size * size];
        for r in 0..size {
            for c in 0..size {
                let (fc, fr) = (c as f64 - 3.0, r as f64 - 3.0);
                let (x, y) = (tl.x + fc * rx + fr * dx, tl.y + fc * ry + fr * dy);
                let mut votes = 0;
                for (ox, oy) in [(0.0, 0.0), (0.25, 0.0), (-0.25, 0.0), (0.0, 0.25), (0.0, -0.25)] {
                    let (sx, sy) = (x + ox * rx + oy * dx, y + ox * ry + oy * dy);
                    if self.at(sx.floor() as i64, sy.floor() as i64) {
                        votes += 1;
                    }
                }
                grid[r * size + c] = votes >= 3;
            }
        }
        // The timing row must alternate: a wrong version guess fails here, cheaply.
        let wrong = (8..size - 8).filter(|&c| grid[6 * size + c] != (c % 2 == 0)).count();
        (wrong * 4 <= size).then_some(grid)
    }
}

fn ratio_ok(s: &[usize; 5]) -> bool {
    let total: usize = s.iter().sum();
    if total < 7 {
        return false;
    }
    let m = total as f64 / 7.0;
    let v = m / 2.0;
    let near = |n: usize, k: f64| (n as f64 - m * k).abs() < v * k;
    near(s[0], 1.0) && near(s[1], 1.0) && near(s[2], 3.0) && near(s[3], 1.0) && near(s[4], 1.0)
}

fn merge(list: &mut Vec<Finder>, f: Finder) {
    for e in list.iter_mut() {
        let close = (e.x - f.x).abs() <= e.module * 1.5 && (e.y - f.y).abs() <= e.module * 1.5;
        if close && f.module < e.module * 2.0 && e.module < f.module * 2.0 {
            let n = e.hits as f64;
            e.x = (e.x * n + f.x) / (n + 1.0);
            e.y = (e.y * n + f.y) / (n + 1.0);
            e.module = (e.module * n + f.module) / (n + 1.0);
            e.hits += 1;
            return;
        }
    }
    list.push(f);
}

// ---- The symbol: format, layout, codewords ------------------------------------

/// Error correction codewords per block, by level (L, M, Q, H) and version.
const ECC_PER_BLOCK: [[u8; 41]; 4] = [
    [0, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [0, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
    [0, 13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [0, 17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
];

/// Blocks, by level (L, M, Q, H) and version.
const BLOCKS: [[u8; 41]; 4] = [
    [0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25],
    [0, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49],
    [0, 1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29, 34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68],
    [0, 1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81],
];

/// The 15 format bits for a level's 2-bit code and a mask, as written in the symbol.
fn format_bits(level_code: u32, mask: u32) -> u32 {
    let data = level_code << 3 | mask;
    let mut rem = data;
    for _ in 0..10 {
        rem = (rem << 1) ^ ((rem >> 9) * 0x537);
    }
    ((data << 10) | (rem & 0x3FF)) ^ 0x5412
}

fn alignment_positions(version: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let size = 17 + 4 * version;
    let n = version / 7 + 2;
    let step = (version * 8 + n * 3 + 5) / (n * 4 - 4) * 2;
    let mut out = vec![6];
    let mut tail: Vec<usize> = (0..n - 1).map(|i| size - 7 - i * step).collect();
    tail.reverse();
    out.extend(tail);
    out
}

fn raw_modules(version: usize) -> usize {
    let mut n = (16 * version + 128) * version + 64;
    if version >= 2 {
        let a = version / 7 + 2;
        n -= (25 * a - 10) * a - 55;
        if version >= 7 {
            n -= 36;
        }
    }
    n
}

/// Which modules are not data: finders, separators, timing, alignment, format and version.
fn function_map(version: usize) -> Vec<bool> {
    let size = 17 + 4 * version;
    let mut f = vec![false; size * size];
    let mut set = |x: usize, y: usize| {
        if x < size && y < size {
            f[y * size + x] = true;
        }
    };
    for i in 0..size {
        set(6, i);
        set(i, 6);
    }
    for (cx, cy) in [(3usize, 3usize), (size - 4, 3), (3, size - 4)] {
        for dy in 0..9 {
            for dx in 0..9 {
                if let (Some(x), Some(y)) = ((cx + dx).checked_sub(4), (cy + dy).checked_sub(4)) {
                    set(x, y);
                }
            }
        }
    }
    let pos = alignment_positions(version);
    let last = pos.len().saturating_sub(1);
    for (i, &ax) in pos.iter().enumerate() {
        for (j, &ay) in pos.iter().enumerate() {
            if (i == 0 && j == 0) || (i == 0 && j == last) || (i == last && j == 0) {
                continue;
            }
            for dy in 0..5 {
                for dx in 0..5 {
                    set(ax + dx - 2, ay + dy - 2);
                }
            }
        }
    }
    for i in 0..9 {
        set(8, i);
        set(i, 8);
    }
    for i in 0..8 {
        set(size - 1 - i, 8);
        set(8, size - 1 - i);
    }
    if version >= 7 {
        for i in 0..18 {
            let (a, b) = (size - 11 + i % 3, i / 3);
            set(a, b);
            set(b, a);
        }
    }
    f
}

fn mask_bit(mask: u32, x: usize, y: usize) -> bool {
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => x * y % 2 + x * y % 3 == 0,
        6 => (x * y % 2 + x * y % 3) % 2 == 0,
        _ => ((x + y) % 2 + x * y % 3) % 2 == 0,
    }
}

/// The text of a sampled grid, or None when it does not check out.
fn read_grid(grid: &[bool], version: usize) -> Option<String> {
    let size = 17 + 4 * version;
    let m = |x: usize, y: usize| grid.get(y * size + x).copied().unwrap_or(false);
    // Format: both copies, the nearest valid word (up to 3 wrong bits).
    let mut a = 0u32;
    let mut b = 0u32;
    let first: Vec<(usize, usize)> = (0..6).map(|i| (8, i)).chain([(8, 7), (8, 8), (7, 8)]).chain((9..15).map(|i| (14 - i, 8))).collect();
    let second: Vec<(usize, usize)> = (0..8).map(|i| (size - 1 - i, 8)).chain((8..15).map(|i| (8, size - 15 + i))).collect();
    for (i, &(x, y)) in first.iter().enumerate() {
        a |= (m(x, y) as u32) << i;
    }
    for (i, &(x, y)) in second.iter().enumerate() {
        b |= (m(x, y) as u32) << i;
    }
    let mut best = (99, 0, 0);
    for code in 0..4 {
        for mask in 0..8 {
            let f = format_bits(code, mask);
            let d = (f ^ a).count_ones().min((f ^ b).count_ones());
            if d < best.0 {
                best = (d, code, mask);
            }
        }
    }
    if best.0 > 3 {
        return None;
    }
    let (_, code, mask) = best;
    let level = [1usize, 0, 3, 2][code as usize]; // format code → L, M, Q, H
    // Codewords, two columns at a time in a zigzag from the bottom right.
    let func = function_map(version);
    let total = raw_modules(version) / 8;
    let mut raw = vec![0u8; total];
    let mut i = 0usize;
    let mut right = size as i64 - 1;
    while right >= 1 {
        if right == 6 {
            right = 5;
        }
        for vert in 0..size {
            for j in 0..2 {
                let x = (right - j) as usize;
                let upward = (right + 1) & 2 == 0;
                let y = if upward { size - 1 - vert } else { vert };
                if !func[y * size + x] && i < total * 8 {
                    if m(x, y) ^ mask_bit(mask, x, y) {
                        raw[i >> 3] |= 1 << (7 - (i & 7));
                    }
                    i += 1;
                }
            }
        }
        right -= 2;
    }
    // Blocks: deinterleave, correct each, keep the data part.
    let blocks = BLOCKS[level][version] as usize;
    let ecc = ECC_PER_BLOCK[level][version] as usize;
    let short_count = blocks - total % blocks;
    let short_len = total / blocks;
    if short_len <= ecc {
        return None;
    }
    let mut parts = vec![Vec::with_capacity(short_len + 1); blocks];
    let mut k = 0;
    for i in 0..=short_len {
        for (j, part) in parts.iter_mut().enumerate() {
            if i != short_len - ecc || j >= short_count {
                part.push(*raw.get(k)?);
                k += 1;
            }
        }
    }
    let gf = Gf::new();
    let mut data = Vec::new();
    for part in parts.iter_mut() {
        if !gf.correct(part, ecc) {
            return None;
        }
        data.extend_from_slice(part.get(..part.len() - ecc)?);
    }
    parse_data(&data, version)
}

fn parse_data(data: &[u8], version: usize) -> Option<String> {
    let mut r = Reader { data, pos: 0 };
    let band = if version <= 9 { 0 } else if version <= 26 { 1 } else { 2 };
    let mut out: Vec<u8> = Vec::new();
    const ALNUM: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    while r.left() >= 4 {
        match r.read(4)? {
            0 => break,
            1 => {
                let mut n = r.read([10, 12, 14][band])? as usize;
                while n >= 3 {
                    let v = r.read(10)?;
                    out.extend(format!("{v:03}").bytes());
                    n -= 3;
                }
                if n == 2 {
                    out.extend(format!("{:02}", r.read(7)?).bytes());
                } else if n == 1 {
                    out.extend(format!("{}", r.read(4)?).bytes());
                }
            }
            2 => {
                let mut n = r.read([9, 11, 13][band])? as usize;
                while n >= 2 {
                    let v = r.read(11)? as usize;
                    out.push(*ALNUM.get(v / 45)?);
                    out.push(*ALNUM.get(v % 45)?);
                    n -= 2;
                }
                if n == 1 {
                    out.push(*ALNUM.get(r.read(6)? as usize)?);
                }
            }
            4 => {
                let n = r.read([8, 16, 16][band])?;
                for _ in 0..n {
                    out.push(r.read(8)? as u8);
                }
            }
            7 => {
                let b = r.read(8)?;
                if b & 0x80 != 0 {
                    r.read(if b & 0x40 == 0 { 8 } else { 16 })?;
                }
            }
            8 => {
                // Kanji: not in an OTP link; kept as a placeholder so the rest still reads.
                let n = r.read([8, 10, 12][band])?;
                for _ in 0..n {
                    r.read(13)?;
                    out.push(b'?');
                }
            }
            _ => return None,
        }
    }
    let text = String::from_utf8_lossy(&out).into_owned();
    (!text.is_empty()).then_some(text)
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn left(&self) -> usize {
        (self.data.len() * 8).saturating_sub(self.pos)
    }
    fn read(&mut self, n: usize) -> Option<u32> {
        if n > self.left() {
            return None;
        }
        let mut v = 0u32;
        for _ in 0..n {
            let byte = *self.data.get(self.pos >> 3)?;
            v = (v << 1) | ((byte >> (7 - (self.pos & 7))) & 1) as u32;
            self.pos += 1;
        }
        Some(v)
    }
}

// ---- Reed–Solomon over GF(256), x^8 + x^4 + x^3 + x^2 + 1, roots α^0… -----------

struct Gf {
    exp: [u8; 512],
    log: [u8; 256],
}

impl Gf {
    fn new() -> Self {
        let mut exp = [0u8; 512];
        let mut log = [0u8; 256];
        let mut x: u32 = 1;
        for i in 0..255 {
            exp[i] = x as u8;
            log[x as usize] = i as u8;
            x <<= 1;
            if x & 0x100 != 0 {
                x ^= 0x11D;
            }
        }
        for i in 255..512 {
            exp[i] = exp[i - 255];
        }
        Gf { exp, log }
    }
    fn mul(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 {
            return 0;
        }
        self.exp[self.log[a as usize] as usize + self.log[b as usize] as usize]
    }
    fn div(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 {
            return 0;
        }
        self.exp[self.log[a as usize] as usize + 255 - self.log[b as usize] as usize]
    }
    fn pow(&self, e: usize) -> u8 {
        self.exp[e % 255]
    }
    /// A polynomial, lowest degree first, at x.
    fn eval_low(&self, p: &[u8], x: u8) -> u8 {
        p.iter().rev().fold(0, |acc, &c| self.mul(acc, x) ^ c)
    }
    fn syndromes(&self, block: &[u8], ecc: usize) -> Vec<u8> {
        (0..ecc).map(|i| block.iter().fold(0, |acc, &c| self.mul(acc, self.pow(i)) ^ c)).collect()
    }

    /// Fixes up to ecc/2 wrong codewords in place; false when it cannot.
    fn correct(&self, block: &mut [u8], ecc: usize) -> bool {
        let s = self.syndromes(block, ecc);
        if s.iter().all(|&v| v == 0) {
            return true;
        }
        // Berlekamp–Massey: the error locator Λ, lowest degree first.
        let (mut c, mut b) = (vec![1u8], vec![1u8]);
        let (mut l, mut m, mut bb) = (0usize, 1usize, 1u8);
        for n in 0..ecc {
            let mut d = s[n];
            for i in 1..=l {
                d ^= self.mul(*c.get(i).unwrap_or(&0), s[n - i]);
            }
            if d == 0 {
                m += 1;
                continue;
            }
            let coef = self.div(d, bb);
            let mut next = c.clone();
            if next.len() < b.len() + m {
                next.resize(b.len() + m, 0);
            }
            for (i, &bi) in b.iter().enumerate() {
                next[i + m] ^= self.mul(coef, bi);
            }
            if 2 * l <= n {
                b = c;
                l = n + 1 - l;
                bb = d;
                m = 1;
            } else {
                m += 1;
            }
            c = next;
        }
        if 2 * l > ecc {
            return false;
        }
        // Chien search: which positions are wrong.
        let n = block.len();
        let errors: Vec<(usize, u8, u8)> = (0..n)
            .filter_map(|p| {
                let deg = n - 1 - p;
                let x_inv = self.pow(255 - deg % 255);
                (self.eval_low(&c, x_inv) == 0).then(|| (p, self.pow(deg), x_inv))
            })
            .collect();
        if errors.len() != l {
            return false;
        }
        // Forney: Ω = S·Λ mod x^ecc; e = X·Ω(X⁻¹) / Λ'(X⁻¹).
        let mut omega = vec![0u8; ecc];
        for (i, &si) in s.iter().enumerate() {
            for (j, &cj) in c.iter().enumerate() {
                if i + j < ecc {
                    omega[i + j] ^= self.mul(si, cj);
                }
            }
        }
        let deriv: Vec<u8> = c.iter().enumerate().skip(1).map(|(i, &v)| if i % 2 == 1 { v } else { 0 }).collect();
        for (p, x, x_inv) in errors {
            let den = self.eval_low(&deriv, x_inv);
            if den == 0 {
                return false;
            }
            let e = self.mul(x, self.div(self.eval_low(&omega, x_inv), den));
            if let Some(v) = block.get_mut(p) {
                *v ^= e;
            }
        }
        self.syndromes(block, ecc).iter().all(|&v| v == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Symbols made by a reference encoder: (text, side, rows as hex bits).
    const FIXTURES: [(&str, usize, &str); 4] = [
        ("HELLO WORLD 123", 21, "fe5bfc13906eb6bb74a5dba2aec10507faafe01b00eff623eb185993f1aa0eee729a806a17fa4d905fe9baf5fdd398aea2d305a8bfead08"),
        ("otpauth://totp/Ditta%20Srl:mario.rossi%40ditta.it?secret=JBSWY3DPEHPK3PXP&issuer=Ditta%20Srl", 41, "fea69a393fc154e392106e91299a4bb75625f135dba22f0932ec1262c27d07faaaaaaafe0124e35e00b722ec8425e636c685afab9782483750a726184532ed5407586983aa097d26cc088b75c6233039120b6ad3b596487a06e540e82991f33faf0311b36deedda7abae73a78925ba2fef48b0252a4d312831c4215aeac83c8adae02e5fe3ecfb0d394d3f81a29102b13b2a6531c249dc9440aa5b622f421061b8d1182f778bfd9bfa80708c1cc67fab31e82a905246ed119ba59be14fedd65784aacaebf7638c4704cf8d275afeb0d453b50"),
        ("otpauth://totp/Portale%20Fornitori:assistenza%40esempio.it?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Portale%20Fornitori&algorithm=SHA256&digits=8&period=60 0123456789012345", 69, "febaab895f28017bfc15b4fb6e61e940106eb0d58c90dc9cf8bb74681d8d5fc00e15dba2d03faff3e89aaec17b0813c56390d107faaaaaaaaaaaaaafe01b0cf651c04e18003a9a2c10fe5da1573968b1e40eb051534f3490dfec32d3c08e17109865f70d25fbbe5ff8aeab5e47d216013a20feb23aef93fcd28dee14af5ed0088ab50df06a32d71f987d3348795555170775b8cd467b77d1d9674e50cf040d6cf984d073c10928a5c744dadbff25836a848e7c177d16cfe2f4d75503ede59e78d21b0ed2ef2e99096fb6d39e6bf7be2e0b2ad8acd9a1111fe32da793b0ede9c249e5d1dfeb9bcc9a33d124fce484c0d87bca7500b5d2023a2cb554b3d2d2143b745c67790e6ed9b0fe258a35309858acc927c3fdafd56c1effbb816fdc457e17947aecb444aea7369a2aef1852bc114436b510482c11c0fc86f7dfb71b04f8d2aee55e6bd2685b3acf3a0d364267c736cf31008b8e144ed1f45ecd41b78e80bee7caa82fa62edb82f6b1c5c317107566895b65eaa53cc5028b253ee3ad5f45b6666e3edb78abdd6b7c43ef86965cc0a1107823a7e04599faf6bae49a89cc56d29123158f4d53a18814e5bfeab2b422699b066619d2e97e4ca3c2d5c2ad58358c297499444c19575d99404fb9784c24e3a634df7a307fa905a7e65ab4c990253243cb6cea62a5e7b040d65734e14d116d87cf309b6bd3614a0ded43136d00fa4093f34527a4a9a94d306fe56dc9fa006ebfa64507ffc447f901cc42b14c24ea1049277851fb0e731fba8aa0affe9728cf9dd5abefc1ebaeae0a2ea8f674eb1a484c4104d1457caca5f70bcfe7e3ed1342c485810"),
        ("https://esempio.it/a?b=1", 45, "fe176e768bfc1202fd26906ea1fc7e94bb7428d343b5dbae11f8b3aec167ec7e2107faaaaaaaafe007091d62004a9b3fc1ada0adfb08a7927eef35a71fb9da17a518d7626e79ba643bf23a14798d5adea62366b85c27108c69da561efa51b476a5d008a44abcb7d1a1127d421bb51be34af838fa7cfb145bdc798444eaba6b602b0517231f9d12ffa8effccfdf64a01c709ef0e3c5d1ea4f6b9b819a289aef3c3a7a100a3bf9397624acdb25f1db80102df38f36ce516ade5ebeee22595899c2a42db06a46f281be362899b6feff9afe007cf4667c6bf8f8aa11ebd04383128314bad53fd66fbdd22351983d6e94af527421050492352b8fe2b7278f968"),
    ];

    fn modules(side: usize, hex: &str) -> Vec<bool> {
        let bits: Vec<bool> = hex.chars().flat_map(|c| {
            let v = c.to_digit(16).unwrap();
            (0..4).rev().map(move |i| v >> i & 1 == 1)
        }).collect();
        bits.into_iter().take(side * side).collect()
    }

    /// The symbol drawn on a page at `scale` px per module (may be fractional), with
    /// a quiet zone, some noise around and optionally gray instead of black.
    fn draw(side: usize, m: &[bool], scale: f64, off: (usize, usize), w: usize, h: usize, ink: u8) -> Vec<u8> {
        let mut px = vec![255u8; w * h * 4];
        // Some text-like noise far from the code.
        for y in 0..h {
            for x in 0..w {
                if (x * 7 + y * 13) % 97 < 3 && (x < off.0 / 2 || y < off.1 / 2) {
                    let i = (y * w + x) * 4;
                    px[i..i + 3].copy_from_slice(&[20, 20, 20]);
                }
            }
        }
        let n = (side as f64 * scale).ceil() as usize;
        for y in 0..n {
            for x in 0..n {
                let (c, r) = ((x as f64 / scale) as usize, (y as f64 / scale) as usize);
                if c < side && r < side && m[r * side + c] {
                    let i = ((off.1 + y) * w + off.0 + x) * 4;
                    px[i..i + 3].copy_from_slice(&[ink, ink, ink]);
                }
            }
        }
        px
    }

    #[test]
    fn reads_reference_symbols_at_screen_scales() {
        for (text, side, hex) in FIXTURES {
            let m = modules(side, hex);
            for scale in [3.0, 4.37, 6.0] {
                let (w, h) = (900, 700);
                let px = draw(side, &m, scale, (310, 220), w, h, 0);
                assert_eq!(decode_rgba(w as u32, h as u32, &px), vec![text.to_string()], "side {side} scale {scale}");
            }
        }
    }

    #[test]
    fn reads_gray_light_on_dark_and_damaged_symbols() {
        let (text, side, hex) = FIXTURES[1];
        let mut m = modules(side, hex);
        // A gray code.
        let px = draw(side, &m, 5.0, (200, 200), 700, 700, 110);
        assert_eq!(decode_rgba(700, 700, &px), vec![text.to_string()]);
        // Light on dark.
        let mut inv = draw(side, &m, 5.0, (200, 200), 700, 700, 0);
        for p in inv.chunks_exact_mut(4) {
            for c in &mut p[..3] {
                *c = 255 - *c;
            }
        }
        assert_eq!(decode_rgba(700, 700, &inv), vec![text.to_string()]);
        // A small logo in the middle: Reed–Solomon fixes it.
        for r in 18..23 {
            for c in 18..23 {
                m[r * side + c] = !m[r * side + c];
            }
        }
        let px = draw(side, &m, 5.0, (200, 200), 700, 700, 0);
        assert_eq!(decode_rgba(700, 700, &px), vec![text.to_string()]);
    }

    #[test]
    fn nothing_from_a_page_without_codes() {
        let px = draw(21, &[false; 441], 4.0, (100, 100), 400, 300, 0);
        assert!(decode_rgba(400, 300, &px).is_empty());
        assert!(decode_rgba(10, 10, &[0; 400]).is_empty());
    }

    #[test]
    fn reed_solomon_fixes_up_to_half_the_ecc() {
        let gf = Gf::new();
        // A valid block: data then the remainder by the generator with roots α^0..α^9.
        let ecc = 10;
        let data: Vec<u8> = (0..16).map(|i| (i * 37 + 11) as u8).collect();
        let mut gen = vec![0u8; ecc - 1];
        gen.push(1);
        let mut root = 1u8;
        for _ in 0..ecc {
            for j in 0..ecc {
                gen[j] = gf.mul(gen[j], root);
                if j + 1 < ecc {
                    gen[j] ^= gen[j + 1];
                }
            }
            root = gf.mul(root, 2);
        }
        let mut rem = vec![0u8; ecc];
        for &b in &data {
            let f = b ^ rem.remove(0);
            rem.push(0);
            for (r, &g) in rem.iter_mut().zip(&gen) {
                *r ^= gf.mul(g, f);
            }
        }
        let block: Vec<u8> = data.iter().chain(&rem).copied().collect();
        let mut bad = block.clone();
        for p in [0, 5, 9, 20, 25] {
            bad[p] ^= 0x5A;
        }
        assert!(gf.correct(&mut bad, ecc));
        assert_eq!(bad, block);
        let mut worse = block.clone();
        for p in [0, 3, 5, 9, 20, 25] {
            worse[p] ^= 0x33;
        }
        assert!(!gf.correct(&mut worse, ecc) || worse != block);
    }
}
