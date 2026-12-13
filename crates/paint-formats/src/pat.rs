//! Photoshop patterns (`.pat`): each pattern is a picture (grey, RGB, indexed or CMYK, 8 bit),
//! stored as Photoshop "virtual memory arrays" (one per channel, raw or PackBits by rows).

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// A pattern: name, size and 8-bit RGBA pixels.
pub struct Pattern {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

struct R<'a> {
    d: &'a [u8],
    p: usize,
}

impl R<'_> {
    fn take(&mut self, n: usize) -> Res<&[u8]> {
        let s = self.d.get(self.p..self.p.checked_add(n).ok_or("PAT: cut off")?).ok_or("PAT: cut off")?;
        self.p += n;
        Ok(s)
    }
    fn u8(&mut self) -> Res<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Res<u16> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Res<u32> {
        let b = self.take(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
}

/// All patterns of a `.pat` file (ones in unsupported modes or 16 bit are skipped).
pub fn load(d: &[u8]) -> Res<Vec<Pattern>> {
    let mut r = R { d, p: 0 };
    if r.take(4)? != b"8BPT" {
        return Err("not a Photoshop pattern file".into());
    }
    let _version = r.u16()?;
    let count = r.u32()?.min(10_000);
    let mut out = Vec::new();
    for _ in 0..count {
        let _pv = r.u32()?;
        let mode = r.u32()?;
        let (h, w) = (r.u16()? as usize, r.u16()? as usize);
        let n = r.u32()?.min(4096) as usize;
        let units: Vec<u16> = (0..n).map(|_| r.u16()).collect::<Res<_>>()?;
        let name = String::from_utf16_lossy(&units).trim_end_matches('\0').to_string();
        let id_len = r.u8()? as usize;
        r.take(id_len)?;
        let palette = if mode == 2 { Some(r.take(768)?.to_vec()) } else { None };
        // virtual memory array list
        let _vv = r.u32()?;
        let len = r.u32()? as usize;
        let end = r.p.checked_add(len).ok_or("PAT: cut off")?.min(d.len());
        r.take(16)?; // rectangle
        let _max_channels = r.u32()?;
        let mut channels: Vec<Vec<u8>> = Vec::new();
        while r.p + 8 <= end {
            let written = r.u32()?;
            if written == 0 {
                continue;
            }
            let clen = r.u32()? as usize;
            if clen == 0 {
                continue;
            }
            let cend = r.p.checked_add(clen).ok_or("PAT: cut off")?.min(end);
            let _depth32 = r.u32()?;
            let (top, left, bottom, right) = (r.u32()? as i32, r.u32()? as i32, r.u32()? as i32, r.u32()? as i32);
            let depth = r.u16()?;
            let comp = r.u8()?;
            let (cw, ch) = ((right - left).max(0) as usize, (bottom - top).max(0) as usize);
            if depth == 8 && cw == w && ch == h && w > 0 && h > 0 && w <= 8192 && h <= 8192 {
                let plane = if comp == 0 {
                    r.take(w * h)?.to_vec()
                } else {
                    let counts: Vec<usize> = (0..h).map(|_| r.u16().map(|c| c as usize)).collect::<Res<_>>()?;
                    let mut plane = Vec::with_capacity(w * h);
                    for c in counts {
                        plane.extend(crate::psd::unpackbits(r.take(c)?, w)?);
                    }
                    plane
                };
                channels.push(plane);
            }
            r.p = cend;
        }
        r.p = end;
        let px = w * h;
        let rgba: Option<Vec<u8>> = match (mode, channels.len()) {
            (1, n) | (8, n) if n >= 1 => Some((0..px).flat_map(|i| {
                let g = channels[0][i];
                [g, g, g, channels.get(1).map_or(255, |a| a[i])]
            }).collect()),
            (3, n) if n >= 3 => Some((0..px).flat_map(|i| [channels[0][i], channels[1][i], channels[2][i], channels.get(3).map_or(255, |a| a[i])]).collect()),
            (2, n) if n >= 1 => palette.as_ref().map(|pal| (0..px).flat_map(|i| {
                let k = channels[0][i] as usize;
                [pal[k * 3], pal[k * 3 + 1], pal[k * 3 + 2], 255]
            }).collect()),
            (4, n) if n >= 4 => Some((0..px).flat_map(|i| {
                // Photoshop stores CMYK inverted (255 = no ink)
                let k = channels[3][i] as u32;
                let f = |c: u8| ((c as u32 * k) / 255) as u8;
                [f(channels[0][i]), f(channels[1][i]), f(channels[2][i]), 255]
            }).collect()),
            _ => None,
        };
        if let Some(rgba) = rgba {
            out.push(Pattern { name, width: w, height: h, rgba });
        }
    }
    if out.is_empty() {
        return Err("no patterns could be read from this file".into());
    }
    Ok(out)
}
