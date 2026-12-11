//! Векторные ядра сведения слоёв (OPT-02, аудит 11.12.2026).
//!
//! Диспетчер по железу: ядра AVX2 включаются, только если процессор их поддерживает
//! (`is_x86_feature_detected!`, проверка кешируется std), иначе — скалярный путь.
//! Ядра повторяют скалярную арифметику операция-в-операцию и НЕ склеивают умножение
//! с сложением в FMA, поэтому результат совпадает со скалярным циклом бит-в-бит.

use crate::pixel::Px;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// Скалярный референс: наложение слоя режима Normal на фон. Прозрачный пиксель
/// (`p[3] == 0`) ничего не вносит — как прежний `continue` в цикле сведения.
pub(crate) fn composite_normal_scalar(dst: &mut [[f32; 4]], src: &[Px], op: f32) {
    let k = 1.0 / crate::pixel::ONE as f32;
    for (dst, p) in dst.iter_mut().zip(src.iter()) {
        let m = (p[3] != 0) as u32 as f32;
        let s = [p[0] as f32 * k * m, p[1] as f32 * k * m, p[2] as f32 * k * m, p[3] as f32 * k * m];
        let sa = s[3] * op;
        let inv = 1.0 - sa;
        *dst = [s[0] * op + dst[0] * inv, s[1] * op + dst[1] * inv, s[2] * op + dst[2] * inv, sa + dst[3] * inv];
    }
}

/// Ядро AVX2: по 4 пикселя за оборот. Прозрачные пиксели возвращаются в фон
/// инструкцией blend (бит-в-бит как скалярный пропуск).
///
/// # Safety
/// Вызывается только после `is_x86_feature_detected!("avx2")`; `dst` и `src` не
/// перекрываются (фон сведения и пиксели слоя — разные буферы).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn composite_normal_avx2(dst: &mut [[f32; 4]], src: &[Px], op: f32) {
    let n = dst.len().min(src.len());
    let k = _mm256_set1_ps(1.0 / crate::pixel::ONE as f32);
    let opv = _mm256_set1_ps(op);
    let one = _mm256_set1_ps(1.0);
    let zero = _mm256_setzero_ps();
    // альфа каждого пикселя (дорожки 3 и 7) во все его четыре дорожки
    let idx = _mm256_setr_epi32(3, 3, 3, 3, 7, 7, 7, 7);
    // SAFETY-условия выполняются вызывающей стороной (см. документацию выше)
    let dptr = dst.as_mut_ptr().cast::<f32>();
    let sptr = src.as_ptr().cast::<u16>();
    let mut i = 0;
    while i + 4 <= n {
        // 4 пикселя u16 (32 байта) → два ymm u32 → два ymm f32 (AoS: rgba rgba)
        let lo = _mm256_cvtepu16_epi32(_mm_loadu_si128(sptr.add(i * 4).cast()));
        let hi = _mm256_cvtepu16_epi32(_mm_loadu_si128(sptr.add(i * 4 + 8).cast()));
        let s0 = _mm256_mul_ps(_mm256_cvtepi32_ps(lo), k);
        let s1 = _mm256_mul_ps(_mm256_cvtepi32_ps(hi), k);
        for (s, off) in [(s0, 0usize), (s1, 8)] {
            // SAFETY: указатели внутрь непрерывных буферов `dst`/`src`, длина гарантирована
            unsafe {
                let a = _mm256_permutevar8x32_ps(s, idx); // альфа пикселя во всех дорожках
                let gt = _mm256_cmp_ps(a, zero, _CMP_GT_OQ); // альфа > 0
                let sa = _mm256_mul_ps(a, opv); // непрозрачность пикселя
                let inv = _mm256_sub_ps(one, sa);
                let d = _mm256_loadu_ps(dptr.add(i * 4 + off));
                let mixed = _mm256_add_ps(_mm256_mul_ps(s, opv), _mm256_mul_ps(d, inv));
                // прозрачный пиксель (gt == 0) — оставить фон как есть
                let out = _mm256_blendv_ps(d, mixed, gt);
                _mm256_storeu_ps(dptr.add(i * 4 + off), out);
            }
        }
        i += 4;
    }
    // хвост — скалярно
    composite_normal_scalar(&mut dst[i..], &src[i..], op);
}

/// Наложить слой режима Normal на фон с непрозрачностью `op` (предумноженные RGBA).
/// На x86-64 с AVX2 работает векторное ядро, иначе — скалярный цикл; результат
/// бит-в-бит одинаков.
pub(crate) fn composite_normal(dst: &mut [[f32; 4]], src: &[Px], op: f32) {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            // SAFETY: ядро чистая арифметика над непрерывными буферами; `dst` — фон
            // сведения, `src` — пиксели слоя, пересечений нет; AVX2 проверен выше.
            unsafe {
                composite_normal_avx2(dst, src, op);
                return;
            }
        }
    }
    composite_normal_scalar(dst, src, op);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Детерминированный псевдослучайный генератор (xorshift64*) — без внешних
    /// зависимостей, воспроизводим между запусками.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.0 = x;
            x.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
    }

    #[test]
    fn avx2_matches_scalar_bit_exact() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for case in 0..200 {
            let len = if case % 4 == 0 { 4096 } else { (rng.next() % 100) as usize + 1 };
            let src: Vec<Px> = (0..len)
                .map(|_| {
                    // смесь: полностью прозрачные, полностью непрозрачные, случайные, граничные (32768)
                    let mode = rng.next() % 4;
                    let a = match mode {
                        0 => 0,
                        1 => crate::pixel::ONE as u16,
                        _ => (rng.next() % (crate::pixel::ONE as u64)) as u16,
                    };
                    let mut c = || (rng.next() % (crate::pixel::ONE as u64)) as u16;
                    [c(), c(), c(), a]
                })
                .collect();
            let op = [0.0f32, 0.35, 0.85, 1.0][(rng.next() % 4) as usize];
            let mut mk = || {
                let mut v = vec![[0.0f32; 4]; len];
                for d in v.iter_mut() {
                    for c in d.iter_mut() {
                        *c = (rng.next() % 1000) as f32 / 1000.0;
                    }
                    d[3] = (rng.next() % 1001) as f32 / 1000.0;
                }
                v
            };
            let mut scalar_dst = mk();
            let mut avx_dst = scalar_dst.clone();
            composite_normal_scalar(&mut scalar_dst, &src, op);
            #[cfg(target_arch = "x86_64")]
            {
                if is_x86_feature_detected!("avx2") {
                    // SAFETY: буферы независимы, AVX2 проверен
                    unsafe {
                        composite_normal_avx2(&mut avx_dst, &src, op);
                    }
                }
            }
            assert_eq!(scalar_dst, avx_dst, "расхождение на кейсе {case} (len {len}, op {op})");
        }
    }

    /// Чистая скорость ядра на плитке 4096 px: скаляр против AVX2 (запускать
    /// через `--ignored`, чтобы не смешивать с обычными тестами).
    #[test]
    #[ignore]
    fn kernel_speed() {
        use std::time::Instant;
        let mut rng = Rng(0x1234_5678_9ABC_DEF0);
        let src: Vec<Px> = (0..crate::tile::TILE_LEN)
            .map(|_| {
                let a = match rng.next() % 3 {
                    0 => 0,
                    1 => crate::pixel::ONE as u16,
                    _ => (rng.next() % (crate::pixel::ONE as u64)) as u16,
                };
                let mut c = || (rng.next() % (crate::pixel::ONE as u64)) as u16;
                [c(), c(), c(), a]
            })
            .collect();
        let mk = || {
            let mut v = vec![[0.5f32; 4]; crate::tile::TILE_LEN];
            for d in v.iter_mut() {
                d[3] = 1.0;
            }
            v
        };
        let iters = 2000;
        let mut dst = mk();
        let t0 = Instant::now();
        for _ in 0..iters {
            composite_normal_scalar(&mut dst, &src, 0.85);
        }
        let dt_scalar = t0.elapsed().as_secs_f64() * 1e3 / iters as f64;
        let mut dst2 = mk();
        #[cfg(target_arch = "x86_64")]
        let dt_avx2 = if is_x86_feature_detected!("avx2") {
            let t0 = Instant::now();
            for _ in 0..iters {
                // SAFETY: буферы независимы, AVX2 проверен
                unsafe {
                    composite_normal_avx2(&mut dst2, &src, 0.85);
                }
            }
            t0.elapsed().as_secs_f64() * 1e3 / iters as f64
        } else {
            f64::NAN
        };
        #[cfg(not(target_arch = "x86_64"))]
        let dt_avx2 = f64::NAN;
        assert_eq!(dst, dst2);
        println!(
            "ядро Normal 4096 px: скаляр {dt_scalar:.3} мс, avx2 {dt_avx2:.3} мс, ускорение {:.1}×",
            dt_scalar / dt_avx2
        );
    }
}