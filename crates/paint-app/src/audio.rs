//! A sound track under the animation, for lip sync: its wave in the timeline, played with
//! the frames, a short blip of it when one steps or scrubs to a frame, and in the video.
//! In the browser (and on the iPad) the browser decodes and plays it (any file it knows:
//! MP3, M4A/AAC, WAV, OGG…); on the desktop WAV files are read and drawn, not played.

/// The loaded sound: its name, length, and loudness 100 times a second (0..=1).
pub struct Track {
    pub name: String,
    pub seconds: f32,
    pub peaks: Vec<f32>,
}

pub const PEAKS_PER_SECOND: f32 = 100.0;

impl Track {
    /// The loudest point between two times, seconds.
    pub fn peak(&self, from: f32, to: f32) -> f32 {
        let a = (from * PEAKS_PER_SECOND).max(0.0) as usize;
        let b = ((to * PEAKS_PER_SECOND).ceil() as usize).min(self.peaks.len());
        self.peaks.get(a..b.max(a)).map_or(0.0, |p| p.iter().fold(0.0f32, |m, v| m.max(*v)))
    }
}

/// Loudness 100 times a second of mono samples at `rate`.
pub fn peaks_of(samples: &[f32], rate: f32) -> Vec<f32> {
    let per = (rate / PEAKS_PER_SECOND).max(1.0) as usize;
    let mut out: Vec<f32> = samples.chunks(per).map(|c| c.iter().fold(0.0f32, |m, v| m.max(v.abs()))).collect();
    let top = out.iter().fold(0.0f32, |m, v| m.max(*v));
    if top > 0.0 {
        out.iter_mut().for_each(|v| *v /= top);
    }
    out
}

/// A WAV file's samples, mixed to one channel, and their rate (PCM 8/16/24/32, float 32).
pub fn read_wav(b: &[u8]) -> Option<(Vec<f32>, f32)> {
    if b.get(0..4)? != b"RIFF" || b.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut at, mut fmt) = (12usize, None);
    while at + 8 <= b.len() {
        let id = &b[at..at + 4];
        let n = u32::from_le_bytes(b[at + 4..at + 8].try_into().ok()?) as usize;
        let body = b.get(at + 8..(at + 8 + n).min(b.len()))?;
        if id == b"fmt " && body.len() >= 16 {
            let tag = u16::from_le_bytes([body[0], body[1]]);
            let ch = u16::from_le_bytes([body[2], body[3]]).max(1) as usize;
            let rate = u32::from_le_bytes(body[4..8].try_into().ok()?) as f32;
            let bits = u16::from_le_bytes([body[14], body[15]]) as usize;
            // WAVE_FORMAT_EXTENSIBLE: the real format in the sub-format
            let tag = if tag == 0xFFFE && body.len() >= 26 { u16::from_le_bytes([body[24], body[25]]) } else { tag };
            fmt = Some((tag, ch, rate, bits));
        } else if id == b"data" {
            let (tag, ch, rate, bits) = fmt?;
            let step = bits / 8;
            if step == 0 || rate <= 0.0 {
                return None;
            }
            let frame = step * ch;
            let one = |s: &[u8]| -> f32 {
                match (tag, bits) {
                    (3, 32) => f32::from_le_bytes(s.try_into().unwrap_or([0; 4])),
                    (_, 8) => (s[0] as f32 - 128.0) / 128.0,
                    (_, 16) => i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0,
                    (_, 24) => (i32::from_le_bytes([0, s[0], s[1], s[2]]) >> 8) as f32 / 8_388_608.0,
                    (_, 32) => i32::from_le_bytes(s.try_into().unwrap_or([0; 4])) as f32 / 2_147_483_648.0,
                    _ => 0.0,
                }
            };
            let out = body.chunks_exact(frame).map(|f| f.chunks_exact(step).map(one).sum::<f32>() / ch as f32).collect();
            return Some((out, rate));
        }
        at += 8 + n + (n & 1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_read_and_peaks() {
        let rate = 8000u32;
        let samples: Vec<i16> = (0..rate).map(|i| if i < rate / 2 { 0 } else { ((i as f32 * 0.3).sin() * 16000.0) as i16 }).collect();
        let mut b = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        b.extend(16u32.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(rate.to_le_bytes());
        b.extend((rate * 2).to_le_bytes());
        b.extend(2u16.to_le_bytes());
        b.extend(16u16.to_le_bytes());
        b.extend(b"data");
        b.extend((samples.len() as u32 * 2).to_le_bytes());
        for s in &samples {
            b.extend(s.to_le_bytes());
        }
        let (v, r) = read_wav(&b).unwrap();
        assert_eq!((v.len(), r), (8000, 8000.0));
        let t = Track { name: String::new(), seconds: 1.0, peaks: peaks_of(&v, r) };
        assert_eq!(t.peaks.len(), 100);
        assert!(t.peak(0.0, 0.4) < 0.01 && t.peak(0.6, 0.9) > 0.9);
    }
}
