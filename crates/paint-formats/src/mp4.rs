//! A small MP4 writer (ISO base media file format): the coded samples a video encoder gives
//! (the browser's own, WebCodecs, on the web and the iPad) put into a file that phones,
//! Photos and video sites play. H.264 video, and optionally AAC sound. The index (`moov`)
//! comes before the data, so the file plays while it is still loading.

/// One track's coded samples.
pub struct Track {
    pub kind: Kind,
    /// Ticks per second for `durations`.
    pub timescale: u32,
    /// The samples: their bytes, whether each starts afresh (a key frame), and how long each
    /// lasts in ticks.
    pub samples: Vec<Vec<u8>>,
    pub keys: Vec<bool>,
    pub durations: Vec<u32>,
}

pub enum Kind {
    /// H.264: the frame size and the decoder's configuration (`avcC`, from the encoder).
    Avc { width: u16, height: u16, avcc: Vec<u8> },
    /// AAC: channels, sample rate and the decoder's configuration (AudioSpecificConfig).
    Aac { channels: u16, rate: u32, config: Vec<u8> },
}

/// A box: its type and contents, the size written in front.
fn bx(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + 8);
    out.extend(((body.len() + 8) as u32).to_be_bytes());
    out.extend(kind);
    out.extend(body);
    out
}

/// A full box: version and flags before the contents.
fn full(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut b = vec![version];
    b.extend(&flags.to_be_bytes()[1..]);
    b.extend(body);
    bx(kind, &b)
}

fn u16b(v: u16) -> [u8; 2] {
    v.to_be_bytes()
}
fn u32b(v: u32) -> [u8; 4] {
    v.to_be_bytes()
}

const MATRIX: [u32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

fn matrix() -> Vec<u8> {
    MATRIX.iter().flat_map(|v| v.to_be_bytes()).collect()
}

impl Track {
    fn duration(&self) -> u64 {
        self.durations.iter().map(|&d| d as u64).sum()
    }

    /// The sample entry (`avc1` or `mp4a`) that says how to decode the samples.
    fn sample_entry(&self) -> Vec<u8> {
        match &self.kind {
            Kind::Avc { width, height, avcc } => {
                let mut b = vec![0u8; 6];
                b.extend(u16b(1)); // data reference
                b.extend([0u8; 16]); // pre_defined, reserved
                b.extend(u16b(*width));
                b.extend(u16b(*height));
                b.extend(u32b(0x0048_0000)); // 72 dpi
                b.extend(u32b(0x0048_0000));
                b.extend(u32b(0));
                b.extend(u16b(1)); // one frame a sample
                let mut name = [0u8; 32];
                let n = b"Paintsane";
                name[0] = n.len() as u8;
                name[1..=n.len()].copy_from_slice(n);
                b.extend(name);
                b.extend(u16b(0x18)); // colour, no alpha
                b.extend((-1i16).to_be_bytes());
                b.extend(bx(b"avcC", avcc));
                bx(b"avc1", &b)
            }
            Kind::Aac { channels, rate, config } => {
                let mut b = vec![0u8; 6];
                b.extend(u16b(1));
                b.extend([0u8; 8]);
                b.extend(u16b(*channels));
                b.extend(u16b(16));
                b.extend([0u8; 4]);
                b.extend(u32b((*rate).min(65535) << 16));
                // the elementary stream descriptor: MPEG-4 audio, its config
                let dsi = desc(5, config);
                let mut dcd = vec![0x40, 0x15]; // MPEG-4 audio, audio stream
                dcd.extend([0, 0, 0]); // buffer size
                dcd.extend(u32b(128_000));
                dcd.extend(u32b(128_000));
                dcd.extend(dsi);
                let dcd = desc(4, &dcd);
                let mut es = u16b(1).to_vec();
                es.push(0);
                es.extend(dcd);
                es.extend(desc(6, &[2]));
                b.extend(full(b"esds", 0, 0, &desc(3, &es)));
                bx(b"mp4a", &b)
            }
        }
    }

    /// The track box; `offsets`: where each sample's bytes start in the file.
    fn trak(&self, id: u32, movie_scale: u32, offsets: &[u64]) -> Vec<u8> {
        let video = matches!(self.kind, Kind::Avc { .. });
        let (w, h) = match &self.kind {
            Kind::Avc { width, height, .. } => (*width as u32, *height as u32),
            _ => (0, 0),
        };
        let movie_dur = (self.duration() * movie_scale as u64 / self.timescale.max(1) as u64) as u32;
        let mut tkhd = Vec::new();
        tkhd.extend(u32b(0));
        tkhd.extend(u32b(0));
        tkhd.extend(u32b(id));
        tkhd.extend(u32b(0));
        tkhd.extend(u32b(movie_dur));
        tkhd.extend([0u8; 8]);
        tkhd.extend(u16b(0)); // layer
        tkhd.extend(u16b(0)); // alternate group
        tkhd.extend(u16b(if video { 0 } else { 0x0100 }));
        tkhd.extend(u16b(0));
        tkhd.extend(matrix());
        tkhd.extend(u32b(w << 16));
        tkhd.extend(u32b(h << 16));
        let tkhd = full(b"tkhd", 0, 3, &tkhd);

        let mut mdhd = Vec::new();
        mdhd.extend(u32b(0));
        mdhd.extend(u32b(0));
        mdhd.extend(u32b(self.timescale));
        mdhd.extend(u32b(self.duration() as u32));
        mdhd.extend(u16b(0x55c4)); // "und"
        mdhd.extend(u16b(0));
        let mdhd = full(b"mdhd", 0, 0, &mdhd);
        let mut hdlr = u32b(0).to_vec();
        hdlr.extend(if video { b"vide" } else { b"soun" });
        hdlr.extend([0u8; 12]);
        hdlr.extend(if video { &b"VideoHandler\0"[..] } else { &b"SoundHandler\0"[..] });
        let hdlr = full(b"hdlr", 0, 0, &hdlr);
        let head = if video { full(b"vmhd", 0, 1, &[0u8; 8]) } else { full(b"smhd", 0, 0, &[0u8; 4]) };
        let dref = full(b"dref", 0, 0, &[u32b(1).as_slice(), &full(b"url ", 0, 1, &[])].concat());
        let dinf = bx(b"dinf", &dref);

        let n = self.samples.len() as u32;
        let stsd = full(b"stsd", 0, 0, &[u32b(1).as_slice(), &self.sample_entry()].concat());
        // durations, run-length
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for &d in &self.durations {
            match runs.last_mut() {
                Some((c, dd)) if *dd == d => *c += 1,
                _ => runs.push((1, d)),
            }
        }
        let mut stts = u32b(runs.len() as u32).to_vec();
        for (c, d) in runs {
            stts.extend(u32b(c));
            stts.extend(u32b(d));
        }
        let stts = full(b"stts", 0, 0, &stts);
        // one sample a chunk
        let stsc = full(b"stsc", 0, 0, &[u32b(1), u32b(1), u32b(1), u32b(1)].concat());
        let mut stsz = u32b(0).to_vec();
        stsz.extend(u32b(n));
        for s in &self.samples {
            stsz.extend(u32b(s.len() as u32));
        }
        let stsz = full(b"stsz", 0, 0, &stsz);
        let big = offsets.last().is_some_and(|&o| o > u32::MAX as u64);
        let mut stco = u32b(n).to_vec();
        for &o in offsets {
            if big {
                stco.extend(o.to_be_bytes());
            } else {
                stco.extend(u32b(o as u32));
            }
        }
        let stco = full(if big { b"co64" } else { b"stco" }, 0, 0, &stco);
        let mut stbl = [stsd, stts, stsc, stsz, stco].concat();
        if video && self.keys.iter().any(|k| !k) {
            let sync: Vec<u32> = self.keys.iter().enumerate().filter(|(_, k)| **k).map(|(i, _)| i as u32 + 1).collect();
            let mut stss = u32b(sync.len() as u32).to_vec();
            for s in sync {
                stss.extend(u32b(s));
            }
            stbl.extend(full(b"stss", 0, 0, &stss));
        }
        let minf = bx(b"minf", &[head, dinf, bx(b"stbl", &stbl)].concat());
        let mdia = bx(b"mdia", &[mdhd, hdlr, minf].concat());
        bx(b"trak", &[tkhd, mdia].concat())
    }
}

/// An MPEG-4 descriptor: tag, length (four bytes, the long form every reader takes), body.
fn desc(tag: u8, body: &[u8]) -> Vec<u8> {
    let n = body.len() as u32;
    let mut out = vec![tag, 0x80 | ((n >> 21) & 0x7f) as u8, 0x80 | ((n >> 14) & 0x7f) as u8, 0x80 | ((n >> 7) & 0x7f) as u8, (n & 0x7f) as u8];
    out.extend(body);
    out
}

/// The whole file: the tracks' samples, interleaved in time, after the index.
pub fn write(tracks: &[Track]) -> Vec<u8> {
    let ftyp = bx(b"ftyp", &[&b"isom"[..], &u32b(0x200), b"isom", b"iso2", b"avc1", b"mp41"].concat());
    let movie_scale = 1000u32;
    // the data's order: by start time, so a player reads sound and picture together
    let mut order: Vec<(u64, usize, usize)> = Vec::new();
    for (t, tr) in tracks.iter().enumerate() {
        let mut at = 0u64;
        for (i, d) in tr.durations.iter().enumerate() {
            order.push((at * 1_000_000 / tr.timescale.max(1) as u64, t, i));
            at += *d as u64;
        }
    }
    order.sort();
    let data_len: u64 = tracks.iter().flat_map(|t| t.samples.iter()).map(|s| s.len() as u64).sum();
    let moov = |base: u64| {
        let mut offsets: Vec<Vec<u64>> = tracks.iter().map(|t| vec![0; t.samples.len()]).collect();
        let mut at = base;
        for &(_, t, i) in &order {
            offsets[t][i] = at;
            at += tracks[t].samples[i].len() as u64;
        }
        let dur = tracks.iter().map(|t| t.duration() * movie_scale as u64 / t.timescale.max(1) as u64).max().unwrap_or(0) as u32;
        let mut mvhd = Vec::new();
        mvhd.extend(u32b(0));
        mvhd.extend(u32b(0));
        mvhd.extend(u32b(movie_scale));
        mvhd.extend(u32b(dur));
        mvhd.extend(u32b(0x0001_0000));
        mvhd.extend(u16b(0x0100));
        mvhd.extend([0u8; 10]);
        mvhd.extend(matrix());
        mvhd.extend([0u8; 24]);
        mvhd.extend(u32b(tracks.len() as u32 + 1));
        let mut body = full(b"mvhd", 0, 0, &mvhd);
        for (t, tr) in tracks.iter().enumerate() {
            body.extend(tr.trak(t as u32 + 1, movie_scale, &offsets[t]));
        }
        bx(b"moov", &body)
    };
    // the index's size does not depend on the offsets in it (unless they pass 4 GB, when
    // 64-bit offsets make it bigger: measured again)
    let mut m = moov(0);
    let mdat_head = if data_len + 8 > u32::MAX as u64 { 16 } else { 8 };
    for _ in 0..2 {
        m = moov((ftyp.len() + m.len()) as u64 + mdat_head);
    }
    let mut out = Vec::with_capacity(ftyp.len() + m.len() + data_len as usize + 16);
    out.extend(ftyp);
    out.extend(m);
    if mdat_head == 16 {
        out.extend(u32b(1));
        out.extend(b"mdat");
        out.extend((data_len + 16).to_be_bytes());
    } else {
        out.extend(u32b((data_len + 8) as u32));
        out.extend(b"mdat");
    }
    for &(_, t, i) in &order {
        out.extend(&tracks[t].samples[i]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads the boxes of `data` (type, start of contents, end).
    fn boxes(data: &[u8]) -> Vec<([u8; 4], usize, usize)> {
        let mut out = Vec::new();
        let mut at = 0;
        while at + 8 <= data.len() {
            let n = u32::from_be_bytes(data[at..at + 4].try_into().unwrap()) as usize;
            let kind: [u8; 4] = data[at + 4..at + 8].try_into().unwrap();
            out.push((kind, at + 8, at + n));
            at += n.max(8);
        }
        out
    }

    #[test]
    fn video_file_layout() {
        let samples: Vec<Vec<u8>> = (0..5u8).map(|i| vec![i; 10 + i as usize]).collect();
        let t = Track { kind: Kind::Avc { width: 64, height: 48, avcc: vec![1, 0x64, 0, 0x1f, 0xff, 0xe0, 0, 0] }, timescale: 1200, keys: vec![true, false, false, false, false], durations: vec![100; 5], samples: samples.clone() };
        let f = write(&[t]);
        let top = boxes(&f);
        let kinds: Vec<&[u8]> = top.iter().map(|(k, _, _)| &k[..]).collect();
        assert_eq!(kinds, [&b"ftyp"[..], b"moov", b"mdat"]);
        assert_eq!(top.last().unwrap().2, f.len());
        // the first sample's offset in stco points at its bytes in mdat
        let moov = &f[top[1].1..top[1].2];
        let pos = moov.windows(4).position(|w| w == b"stco").unwrap();
        let first = u32::from_be_bytes(moov[pos + 12..pos + 16].try_into().unwrap()) as usize;
        assert_eq!(first, top[2].1);
        assert_eq!(&f[first..first + 10], &samples[0][..]);
        let last = u32::from_be_bytes(moov[pos + 12 + 16..pos + 16 + 16].try_into().unwrap()) as usize;
        assert_eq!(&f[last..last + 14], &samples[4][..]);
        assert!(moov.windows(4).any(|w| w == b"stss"));
    }

    #[test]
    fn sound_and_picture_interleaved() {
        let v = Track { kind: Kind::Avc { width: 16, height: 16, avcc: vec![1] }, timescale: 24, keys: vec![true; 2], durations: vec![1; 2], samples: vec![vec![1; 4], vec![2; 4]] };
        let a = Track { kind: Kind::Aac { channels: 2, rate: 48000, config: vec![0x11, 0x90] }, timescale: 48000, keys: vec![true; 3], durations: vec![1024; 3], samples: vec![vec![9; 3]; 3] };
        let f = write(&[v, a]);
        let top = boxes(&f);
        let moov = &f[top[1].1..top[1].2];
        assert_eq!(moov.windows(4).filter(|w| *w == b"trak").count(), 2);
        assert!(moov.windows(4).any(|w| w == b"esds"));
        assert_eq!(top[2].2 - top[2].1, 4 + 4 + 9);
    }
}
