//! Анимация как в Clip Studio Paint: папка анимации — дорожка, её вложенные слои — кадры
//! (cel), на шкале времени у кадров (frame) стоят метки «с этого кадра показывать cel»; cel
//! держится до следующей метки (пустая метка — пустой кадр). Таймлайн документа: частота кадров,
//! число кадров, отрезок проигрывания, текущий кадр, Onion skin.

use std::collections::BTreeMap;

/// Onion skin: сколько кадров до и после показывать, непрозрачность ближнего и шаг
/// ослабления, окраска (как «Монохром» в CSP) и её цвета.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Onion {
    pub before: u8,
    pub after: u8,
    pub opacity: f32,
    pub step: f32,
    pub tint: bool,
    pub color_before: [u8; 3],
    pub color_after: [u8; 3],
}

impl Default for Onion {
    fn default() -> Self {
        Self { before: 1, after: 1, opacity: 0.4, step: 0.15, tint: true, color_before: [230, 60, 60], color_after: [60, 110, 230] }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Timeline {
    /// Таймлайн включён: у папок анимации виден только cel текущего кадра.
    pub enabled: bool,
    pub fps: u16,
    /// Число кадров (1…).
    pub frames: u32,
    /// Отрезок проигрывания (с нуля, включительно).
    pub start: u32,
    pub end: u32,
    /// Текущий кадр (с нуля).
    pub frame: u32,
    pub onion_on: bool,
    pub onion: Onion,
    pub looped: bool,
    /// When looping: forth and back (1 2 3 2 1 2 3…) rather than round.
    pub pingpong: bool,
}

impl Default for Timeline {
    fn default() -> Self {
        Self { enabled: false, fps: 12, frames: 24, start: 0, end: 23, frame: 0, onion_on: false, onion: Onion::default(), looped: true, pingpong: false }
    }
}

impl Timeline {
    /// Кадр в пределах таймлайна.
    pub fn clamp(&mut self) {
        self.frames = self.frames.clamp(1, 100_000);
        self.fps = self.fps.clamp(1, 120);
        self.end = self.end.min(self.frames - 1);
        self.start = self.start.min(self.end);
        self.frame = self.frame.min(self.frames - 1);
    }

    pub fn to_text(&self) -> String {
        let o = &self.onion;
        format!(
            "fps {}\nframes {}\nrange {} {}\nframe {}\nloop {}\nonion {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            self.fps,
            self.frames,
            self.start,
            self.end,
            self.frame,
            self.looped as u8,
            self.onion_on as u8,
            o.before,
            o.after,
            o.opacity,
            o.step,
            o.tint as u8,
            o.color_before[0],
            o.color_before[1],
            o.color_before[2],
            o.color_after[0],
            o.color_after[1],
            o.color_after[2],
            self.enabled as u8,
        ) + if self.pingpong { "pingpong 1\n" } else { "" }
    }

    /// The frames played once round, in order: the range, and back again for ping-pong.
    pub fn play_order(&self) -> Vec<u32> {
        let (a, b) = (self.start, self.end.max(self.start));
        let mut v: Vec<u32> = (a..=b).collect();
        if self.looped && self.pingpong && b > a + 1 {
            v.extend((a + 1..b).rev());
        }
        v
    }

    /// The frame `step` frames after the start of playing (`None` — played once, stopped).
    pub fn frame_after(&self, step: u64) -> Option<u32> {
        let order = self.play_order();
        let n = order.len() as u64;
        if step >= n && !self.looped {
            return None;
        }
        Some(order[(step % n.max(1)) as usize])
    }

    /// Читает строки таймлайна из текста (незнакомые пропускает).
    pub fn read_text(&mut self, s: &str) {
        for line in s.lines() {
            let mut it = line.split_ascii_whitespace();
            let key = it.next().unwrap_or("");
            let n: Vec<f64> = it.filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
            let u = |i: usize| n.get(i).map(|v| v.max(0.0) as u32);
            match key {
                "fps" => self.fps = u(0).unwrap_or(12) as u16,
                "frames" => self.frames = u(0).unwrap_or(24),
                "range" => {
                    self.start = u(0).unwrap_or(0);
                    self.end = u(1).unwrap_or(0);
                }
                "frame" => self.frame = u(0).unwrap_or(0),
                "loop" => self.looped = u(0) != Some(0),
                "pingpong" => self.pingpong = u(0) == Some(1),
                "onion" if n.len() >= 13 => {
                    self.onion_on = n[0] != 0.0;
                    let o = &mut self.onion;
                    o.before = n[1].clamp(0.0, 10.0) as u8;
                    o.after = n[2].clamp(0.0, 10.0) as u8;
                    o.opacity = (n[3] as f32).clamp(0.0, 1.0);
                    o.step = (n[4] as f32).clamp(0.0, 1.0);
                    o.tint = n[5] != 0.0;
                    o.color_before = [n[6], n[7], n[8]].map(|v| v.clamp(0.0, 255.0) as u8);
                    o.color_after = [n[9], n[10], n[11]].map(|v| v.clamp(0.0, 255.0) as u8);
                    self.enabled = n[12] != 0.0;
                }
                _ => {}
            }
        }
        self.clamp();
    }
}

/// An in-between of two drawings, `t` of the way from `a` to `b` (0..=1): each moved
/// along by how their middles differ, and the two mixed — a guide to draw the real in-between
/// over, as a clean-up artist would.
pub fn inbetween(a: &crate::tile::ColorMap, b: &crate::tile::ColorMap, t: f32) -> crate::tile::ColorMap {
    use crate::pixel::{from_f32, to_f32};
    use crate::tile::{ColorMap, TILE};
    let t = t.clamp(0.0, 1.0);
    // the middle of a drawing, weighted by how solid it is
    let middle = |m: &ColorMap| {
        let (mut sx, mut sy, mut sw) = (0.0f64, 0.0f64, 0.0f64);
        for (&(tx, ty), tile) in &m.tiles {
            for (i, p) in tile.0.iter().enumerate() {
                let w = p[3] as f64;
                if w > 0.0 {
                    sx += w * (tx * TILE + i as i32 % TILE) as f64;
                    sy += w * (ty * TILE + i as i32 / TILE) as f64;
                    sw += w;
                }
            }
        }
        (sw > 0.0).then(|| (sx / sw, sy / sw))
    };
    let (ma, mb) = (middle(a), middle(b));
    let (dx, dy) = match (ma, mb) {
        (Some(p), Some(q)) => (q.0 - p.0, q.1 - p.1),
        _ => (0.0, 0.0),
    };
    // each drawing shifted to the in-between's place, with its share
    let mut acc: std::collections::HashMap<(i32, i32), [f32; 4]> = std::collections::HashMap::new();
    for (m, sx, sy, share) in [(a, dx * t as f64, dy * t as f64, 1.0 - t), (b, -dx * (1.0 - t) as f64, -dy * (1.0 - t) as f64, t)] {
        let (ox, oy) = (sx.round() as i32, sy.round() as i32);
        for (&(tx, ty), tile) in &m.tiles {
            for (i, p) in tile.0.iter().enumerate() {
                if p[3] == 0 {
                    continue;
                }
                let c = to_f32(*p);
                let e = acc.entry((tx * TILE + i as i32 % TILE + ox, ty * TILE + i as i32 / TILE + oy)).or_insert([0.0; 4]);
                for k in 0..4 {
                    e[k] += c[k] * share;
                }
            }
        }
    }
    let mut out = ColorMap::new();
    for ((x, y), c) in acc {
        out.set(x, y, from_f32(c));
    }
    out
}

/// Дорожка папки анимации: кадр → имя cel (пустое — пустой кадр).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimTrack {
    pub keys: BTreeMap<u32, String>,
    /// Cels shown in every frame: under the frame's drawing (a background) and over it (a
    /// foreground), as in Procreate's animation assist.
    pub background: Option<String>,
    pub foreground: Option<String>,
}

impl AnimTrack {
    /// Метка, действующая в кадре `f` (кадр метки и имя cel).
    pub fn key_at(&self, f: u32) -> Option<(u32, &str)> {
        self.keys.range(..=f).next_back().map(|(k, v)| (*k, v.as_str()))
    }

    /// Hold the drawing shown in frame `f` `delta` frames longer (shorter when negative): the
    /// keys after it move. Shorter stops at one frame. False — nothing to change.
    pub fn hold(&mut self, f: u32, delta: i32) -> bool {
        let Some((at, _)) = self.key_at(f) else { return false };
        let next = self.keys.range(at + 1..).next().map(|(k, _)| *k);
        let Some(next) = next else { return false };
        let d = if delta < 0 { -((-delta).min((next - at - 1) as i32)) } else { delta };
        if d == 0 {
            return false;
        }
        let later: Vec<(u32, String)> = self.keys.range(at + 1..).map(|(k, v)| (*k, v.clone())).collect();
        for (k, _) in &later {
            self.keys.remove(k);
        }
        for (k, v) in later {
            self.keys.insert((k as i64 + d as i64) as u32, v);
        }
        true
    }

    /// Cel кадра `f` (`None` — пустой кадр или до первой метки).
    pub fn cel_at(&self, f: u32) -> Option<&str> {
        self.key_at(f).map(|(_, v)| v).filter(|v| !v.is_empty())
    }

    /// Соседние cel для Onion skin: `n` предыдущих и `m` следующих меток с cel (ближние
    /// первыми), без cel текущего кадра.
    pub fn neighbours(&self, f: u32, n: usize, m: usize) -> (Vec<&str>, Vec<&str>) {
        let cur = self.key_at(f).map(|(k, _)| k);
        let before = self.keys.range(..cur.unwrap_or(0)).rev().filter(|(_, v)| !v.is_empty()).map(|(_, v)| v.as_str()).take(if cur.is_some() { n } else { 0 }).collect();
        let after = self.keys.range(f + 1..).filter(|(_, v)| !v.is_empty()).map(|(_, v)| v.as_str()).take(m).collect();
        (before, after)
    }

    /// Переименовать cel во всех метках.
    pub fn rename(&mut self, from: &str, to: &str) {
        for v in self.keys.values_mut().chain(self.background.iter_mut()).chain(self.foreground.iter_mut()) {
            if v == from {
                *v = to.to_string();
            }
        }
    }

    pub fn to_text(&self) -> String {
        let mut s: String = self.keys.iter().map(|(k, v)| format!("key {k} {v}\n")).collect();
        if let Some(b) = &self.background {
            s += &format!("background {b}\n");
        }
        if let Some(f) = &self.foreground {
            s += &format!("foreground {f}\n");
        }
        s
    }

    pub fn from_text(s: &str) -> AnimTrack {
        let mut t = AnimTrack::default();
        for line in s.lines() {
            if let Some(b) = line.strip_prefix("background ") {
                t.background = Some(b.to_string());
                continue;
            }
            if let Some(f) = line.strip_prefix("foreground ") {
                t.foreground = Some(f.to_string());
                continue;
            }
            let Some(rest) = line.strip_prefix("key ") else { continue };
            let (k, name) = rest.split_once(' ').unwrap_or((rest, ""));
            if let Ok(k) = k.trim().parse::<u32>() {
                if t.keys.len() < 100_000 {
                    t.keys.insert(k, name.to_string());
                }
            }
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cels_hold_until_next_key() {
        let mut t = AnimTrack::default();
        t.keys.insert(0, "1".into());
        t.keys.insert(3, "2".into());
        t.keys.insert(5, String::new());
        t.keys.insert(7, "3".into());
        let at: Vec<Option<&str>> = (0..9).map(|f| t.cel_at(f)).collect();
        assert_eq!(at, vec![Some("1"), Some("1"), Some("1"), Some("2"), Some("2"), None, None, Some("3"), Some("3")]);
        assert_eq!(t.neighbours(4, 2, 2), (vec!["1"], vec!["3"]));
        assert_eq!(t.neighbours(7, 1, 1), (vec!["2"], vec![]));
        assert_eq!(AnimTrack::from_text(&t.to_text()), t);
        let mut tl = Timeline { enabled: true, fps: 8, frames: 30, start: 2, end: 20, frame: 5, onion_on: true, looped: false, ..Default::default() };
        tl.onion.before = 3;
        let mut back = Timeline::default();
        back.read_text(&tl.to_text());
        assert_eq!(back, tl);
    }

    #[test]
    fn pingpong_and_hold() {
        let mut t = Timeline { start: 0, end: 3, frames: 10, looped: true, pingpong: true, ..Default::default() };
        assert_eq!(t.play_order(), [0, 1, 2, 3, 2, 1]);
        assert_eq!(t.frame_after(7), Some(1));
        t.looped = false;
        assert_eq!(t.play_order(), [0, 1, 2, 3]);
        assert_eq!(t.frame_after(4), None);
        let mut s = Timeline::default();
        s.read_text(&Timeline { pingpong: true, ..Default::default() }.to_text());
        assert!(s.pingpong);
        let mut a = AnimTrack::default();
        a.keys.insert(0, "1".into());
        a.keys.insert(2, "2".into());
        a.keys.insert(4, "3".into());
        assert!(a.hold(1, 2));
        assert_eq!(a.keys.keys().copied().collect::<Vec<_>>(), [0, 4, 6]);
        assert!(a.hold(5, -9));
        assert_eq!(a.keys.keys().copied().collect::<Vec<_>>(), [0, 4, 5]);
        assert!(!a.hold(5, 1));
    }

    #[test]
    fn background_foreground_kept() {
        let mut a = AnimTrack::default();
        a.keys.insert(0, "1".into());
        a.background = Some("Фон".into());
        a.foreground = Some("2 3".into());
        let b = AnimTrack::from_text(&a.to_text());
        assert_eq!(a, b);
        let mut c = b.clone();
        c.rename("Фон", "Небо");
        assert_eq!(c.background.as_deref(), Some("Небо"));
    }

    #[test]
    fn inbetween_moves_halfway() {
        use crate::tile::ColorMap;
        let dot = |x0: i32| {
            let mut m = ColorMap::new();
            for y in 10..20 {
                for x in x0..x0 + 10 {
                    m.set(x, y, crate::pixel::from_rgba8([0, 0, 0, 255]));
                }
            }
            m
        };
        let mid = inbetween(&dot(0), &dot(100), 0.5);
        // a whole dot at the middle, not two half dots at the ends
        assert!(crate::pixel::to_f32(mid.get(55, 15))[3] > 0.99);
        assert_eq!(mid.get(5, 15)[3], 0);
        assert_eq!(mid.get(105, 15)[3], 0);
    }

}
