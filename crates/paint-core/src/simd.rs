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

/// Скалярный референс Multiply/Screen: по пикселю через `blend::composite`
/// (прежний цикл быстрого пути сведения).
pub(crate) fn composite_mul_screen_scalar(
    dst: &mut [[f32; 4]],
    src: &[Px],
    op: f32,
    mode: crate::blend::BlendMode,
) {
    for (dst, p) in dst.iter_mut().zip(src.iter()) {
        if p[3] != 0 {
            *dst = crate::blend::composite(mode, *dst, crate::pixel::to_f32(*p), op);
        }
    }
}

/// Ядро AVX2 Multiply/Screen: по 4 пикселя за оборот. Повторяет скалярную
/// формулу операция-в-операцию (деления `vdivps` округляются так же, как у
/// скаляра; FMA нет). Прозрачные пиксели слоя (`sa <= 0`) и пиксели с
/// прозрачным фоном (`da <= 0`, формула Normal) расставлены blend'ами —
/// NaN от деления на ноль в неиспользуемых дорожках никуда не утекает.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn mul_screen_avx2_inner<const SCREEN: bool>(dst: &mut [[f32; 4]], src: &[Px], op: f32) {
    let n = dst.len().min(src.len());
    let k = _mm256_set1_ps(1.0 / crate::pixel::ONE as f32);
    let opv = _mm256_set1_ps(op);
    let one = _mm256_set1_ps(1.0);
    let zero = _mm256_setzero_ps();
    // альфа пикселя (дорожки 3 и 7) во все четыре его дорожки
    let idx = _mm256_setr_epi32(3, 3, 3, 3, 7, 7, 7, 7);
    // маска дорожек альфы (знак установлен — blend берёт out_a)
    let alpha_lanes = _mm256_castsi256_ps(_mm256_setr_epi32(0, 0, 0, -1, 0, 0, 0, -1));
    // SAFETY-условия выполняются вызывающей стороной (см. `composite_mul_screen`)
    let dptr = dst.as_mut_ptr().cast::<f32>();
    let sptr = src.as_ptr().cast::<u16>();
    let mut i = 0;
    while i + 4 <= n {
        let lo = _mm256_cvtepu16_epi32(_mm_loadu_si128(sptr.add(i * 4).cast()));
        let hi = _mm256_cvtepu16_epi32(_mm_loadu_si128(sptr.add(i * 4 + 8).cast()));
        for (off, v) in [(0usize, lo), (8usize, hi)] {
            let s_prem = _mm256_mul_ps(_mm256_cvtepi32_ps(v), k);
            // SAFETY: указатели внутрь непрерывных буферов `dst`/`src`, длина гарантирована
            unsafe {
                let d = _mm256_loadu_ps(dptr.add(i * 4 + off));
                let a_b = _mm256_permutevar8x32_ps(s_prem, idx); // альфа слоя
                let sa = _mm256_mul_ps(a_b, opv); // непрозрачность пикселя
                let d_b = _mm256_permutevar8x32_ps(d, idx); // альфа фона
                let out_a = _mm256_sub_ps(_mm256_add_ps(sa, d_b), _mm256_mul_ps(sa, d_b));
                let s_unpre = _mm256_div_ps(s_prem, a_b); // непредумноженный цвет слоя
                let b_unpre = _mm256_div_ps(d, d_b); // непредумноженный цвет фона
                let t1 = _mm256_mul_ps(_mm256_mul_ps(sa, _mm256_sub_ps(one, d_b)), s_unpre);
                let t2 = _mm256_mul_ps(_mm256_mul_ps(d_b, _mm256_sub_ps(one, sa)), b_unpre);
                let mixed = if SCREEN {
                    _mm256_sub_ps(_mm256_add_ps(b_unpre, s_unpre), _mm256_mul_ps(b_unpre, s_unpre))
                } else {
                    _mm256_mul_ps(b_unpre, s_unpre)
                };
                let t3 = _mm256_mul_ps(_mm256_mul_ps(sa, d_b), mixed);
                let rgb_gen = _mm256_add_ps(_mm256_add_ps(t1, t2), t3);
                // da <= 0: формула Normal (`src*op + dst*(1-sa)`)
                let rgb_nor = _mm256_add_ps(
                    _mm256_mul_ps(s_prem, opv),
                    _mm256_mul_ps(d, _mm256_sub_ps(one, sa)),
                );
                let gt_da = _mm256_cmp_ps(d_b, zero, _CMP_GT_OQ);
                let rgb = _mm256_blendv_ps(rgb_nor, rgb_gen, gt_da);
                // sa <= 0: слой прозрачен — оставить фон
                let gt_sa = _mm256_cmp_ps(sa, zero, _CMP_GT_OQ);
                let rgb = _mm256_blendv_ps(d, rgb, gt_sa);
                let out = _mm256_blendv_ps(rgb, out_a, alpha_lanes);
                _mm256_storeu_ps(dptr.add(i * 4 + off), out);
            }
        }
        i += 4;
    }
    let mode = if SCREEN {
        crate::blend::BlendMode::Screen
    } else {
        crate::blend::BlendMode::Multiply
    };
    composite_mul_screen_scalar(&mut dst[i..], &src[i..], op, mode);
}

/// Накладывает слой Multiply или Screen на фон. На x86-64 с AVX2 — векторное
/// ядро, иначе — скалярный цикл через `blend::composite`; результат бит-в-бит
/// одинаков. Вызывать только с режимами Multiply/Screen.
pub(crate) fn composite_mul_screen(
    dst: &mut [[f32; 4]],
    src: &[Px],
    op: f32,
    mode: crate::blend::BlendMode,
) {
    debug_assert!(matches!(
        mode,
        crate::blend::BlendMode::Multiply | crate::blend::BlendMode::Screen
    ));
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            // SAFETY: ядро чистая арифметика над непрерывными буферами; `dst` — фон
            // сведения, `src` — пиксели слоя, пересечений нет; AVX2 проверен выше.
            unsafe {
                if mode == crate::blend::BlendMode::Screen {
                    mul_screen_avx2_inner::<true>(dst, src, op);
                } else {
                    mul_screen_avx2_inner::<false>(dst, src, op);
                }
                return;
            }
        }
    }
    composite_mul_screen_scalar(dst, src, op, mode);
}

/// Единая точка входа быстрого пути сведения: диспетч по режиму наложения и
/// по железу. Режимы вне Normal/Multiply/Screen идут прежним скалярным циклом.
pub(crate) fn composite_layer(
    dst: &mut [[f32; 4]],
    src: &[Px],
    op: f32,
    mode: crate::blend::BlendMode,
) {
    use crate::blend::BlendMode;
    match mode {
        BlendMode::Normal => composite_normal(dst, src, op),
        BlendMode::Multiply | BlendMode::Screen => composite_mul_screen(dst, src, op, mode),
        _ => {
            for (dst, p) in dst.iter_mut().zip(src.iter()) {
                if p[3] != 0 {
                    *dst = crate::blend::composite(mode, *dst, crate::pixel::to_f32(*p), op);
                }
            }
        }
    }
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

    #[test]
    fn mul_screen_matches_scalar_bitwise() {
        // Случайные слои и фоны, включая прозрачные пиксели слоя и фона
        // (деление на ноль) и непрозрачность 0 — ядро обязано совпасть
        // с прежним циклом бит-в-бит.
        let mut rng = Rng(0x5EED_1234_ABCD_0001);
        let mut case = 0usize;
        for &mode in &[
            crate::blend::BlendMode::Multiply,
            crate::blend::BlendMode::Screen,
        ] {
            for &op in &[0.0f32, 0.35, 0.85, 1.0] {
                for len in [1usize, 7, 4096] {
                    let src: Vec<Px> = (0..len)
                        .map(|_| {
                            let mut c = || (rng.next() % 1001) as u16;
                            let mut p = [c(), c(), c(), crate::pixel::ONE as u16];
                            // каждый 7-й пиксель — полностью прозрачный слой
                            if rng.next().is_multiple_of(7) {
                                p[3] = 0;
                            }
                            p
                        })
                        .collect();
                    let dst: Vec<[f32; 4]> = (0..len)
                        .map(|_| {
                            let mut c = || (rng.next() % 1001) as f32 / 1000.0;
                            let mut d = [c(), c(), c(), 1.0f32];
                            // каждый 11-й пиксель — прозрачный фон (da = 0)
                            if rng.next().is_multiple_of(11) {
                                d[3] = 0.0;
                            }
                            d
                        })
                        .collect();
                    let mut expect = dst.clone();
                    composite_mul_screen_scalar(&mut expect, &src, op, mode);
                    let mut got = dst;
                    composite_mul_screen(&mut got, &src, op, mode);
                    assert_eq!(expect, got, "расхождение {mode:?} op={op} len={len} (кейс {case})");
                    case += 1;
                }
            }
        }
    }

    /// Чистая скорость ядра Multiply на плитке 4096 px (запускать через
    /// `--ignored`, чтобы не смешивать с обычными тестами).
    #[test]
    #[ignore]
    fn kernel_speed_mul() {
        use std::time::Instant;
        let mut rng = Rng(0xABCD_1234_5678_9EF0);
        let src: Vec<Px> = (0..crate::tile::TILE_LEN)
            .map(|_| {
                let mut c = || (rng.next() % (crate::pixel::ONE as u64)) as u16;
                [c(), c(), c(), crate::pixel::ONE as u16]
            })
            .collect();
        let mk = || vec![[0.25f32, 0.5, 0.75, 1.0]; crate::tile::TILE_LEN];
        let mode = crate::blend::BlendMode::Multiply;
        let iters = 2000;
        let mut dst = mk();
        let t0 = Instant::now();
        for _ in 0..iters {
            composite_mul_screen_scalar(&mut dst, &src, 0.85, mode);
        }
        let dt_scalar = t0.elapsed().as_secs_f64() * 1e3 / iters as f64;
        let mut dst2 = mk();
        #[cfg(target_arch = "x86_64")]
        let dt_avx2 = if is_x86_feature_detected!("avx2") {
            let t0 = Instant::now();
            for _ in 0..iters {
                composite_mul_screen(&mut dst2, &src, 0.85, mode);
            }
            t0.elapsed().as_secs_f64() * 1e3 / iters as f64
        } else {
            f64::NAN
        };
        #[cfg(not(target_arch = "x86_64"))]
        let dt_avx2 = f64::NAN;
        assert_eq!(dst, dst2);
        println!(
            "ядро Multiply 4096 px: скаляр {dt_scalar:.3} мс, avx2 {dt_avx2:.3} мс, ускорение {:.1}×",
            dt_scalar / dt_avx2
        );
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