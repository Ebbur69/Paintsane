//! MyPaint brushes (`.myb`, JSON; also used by Krita's MyPaint engine and GIMP): the base size,
//! opacity, hardness, spacing, pressure on size and opacity, smudge and eraser become a round brush.

use crate::brush_tip::ImportedBrush;
use serde_json::Value;

type Res<T> = Result<T, String>;

/// Base value of a setting and, if it has a pressure curve, its value at zero and full pressure.
fn setting(s: &Value, key: &str) -> Option<(f32, Option<(f32, f32)>)> {
    let v = s.get(key)?;
    let base = v.get("base_value")?.as_f64()? as f32;
    let pressure = v.get("inputs").and_then(|i| i.get("pressure")).and_then(|p| p.as_array()).and_then(|pts| {
        let pt = |p: &Value| Some((p.get(0)?.as_f64()? as f32, p.get(1)?.as_f64()? as f32));
        let first = pt(pts.first()?)?;
        let last = pt(pts.last()?)?;
        // value added to the base at zero and at full pressure
        let at = |x: f32| if (last.0 - first.0).abs() < 1e-6 { first.1 } else { first.1 + (last.1 - first.1) * ((x - first.0) / (last.0 - first.0)).clamp(0.0, 1.0) };
        Some((at(0.0), at(1.0)))
    });
    Some((base, pressure))
}

/// Read one `.myb` brush; `name` comes from the file name.
pub fn load(data: &[u8], name: &str) -> Res<ImportedBrush> {
    let root: Value = serde_json::from_slice(data).map_err(|e| format!("MyPaint brush: {e}"))?;
    let s = root.get("settings").ok_or("MyPaint brush: no settings (old version 1/2 brushes are not read)")?;
    let mut skipped: Vec<&'static str> = Vec::new();
    // radius is logarithmic: radius = e^value; diameter = 2·radius
    let (r_log, r_press) = setting(s, "radius_logarithmic").unwrap_or((2.0, None));
    let size = (2.0 * r_log.exp()).clamp(1.0, 1000.0);
    let mut b = ImportedBrush::new(name, size);
    if let Some((lo, hi)) = r_press {
        let small = 2.0 * (r_log + lo).exp();
        let big = 2.0 * (r_log + hi).exp();
        if big > small + 0.5 {
            b.size = big.clamp(1.0, 1000.0);
            b.size_pressure = Some((small / big).clamp(0.0, 1.0));
        }
    }
    let (op, op_press) = setting(s, "opaque").unwrap_or((1.0, None));
    let mul = setting(s, "opaque_multiply");
    let mut density = op.clamp(0.0, 1.0);
    let mut lo_density = None;
    if let Some((lo, hi)) = op_press {
        density = (op + hi).clamp(0.0, 1.0);
        lo_density = Some(((op + lo).clamp(0.0, 1.0) / density.max(0.01)).clamp(0.0, 1.0));
    }
    // "opaque_multiply" with a pressure curve is MyPaint's usual way to fade with light pressure
    if let Some((base, Some((lo, hi)))) = mul {
        let (a, z) = ((base + lo).clamp(0.0, 1.0), (base + hi).clamp(0.0, 1.0));
        if z > 0.0 {
            density *= z;
            lo_density = Some((a / z).clamp(0.0, 1.0));
        }
    }
    b.density = density.max(0.02);
    b.density_pressure = lo_density;
    b.hardness = setting(s, "hardness").map_or(0.8, |v| v.0.clamp(0.0, 1.0));
    // dabs per radius → spacing as a share of the diameter
    let dabs = setting(s, "dabs_per_actual_radius").map_or(2.0, |v| v.0) + setting(s, "dabs_per_basic_radius").map_or(0.0, |v| v.0);
    if dabs > 0.1 {
        b.spacing = Some((0.5 / dabs).clamp(0.01, 2.0));
    }
    let smudge = setting(s, "smudge").map_or(0.0, |v| v.0);
    if smudge > 0.5 {
        b.smudge = true;
    } else if smudge > 0.05 {
        b.mix = Some((smudge.clamp(0.0, 1.0), 0.0));
    }
    b.erase = setting(s, "eraser").is_some_and(|v| v.0 > 0.5);
    if setting(s, "offset_by_random").is_some_and(|v| v.0 > 0.05) {
        skipped.push("random offset");
    }
    if setting(s, "color_h").is_some_and(|v| v.1.is_some()) || setting(s, "change_color_h").is_some_and(|v| v.0.abs() > 0.01) {
        skipped.push("colour dynamics");
    }
    if setting(s, "elliptical_dab_ratio").is_some_and(|v| v.0 > 1.05) {
        let ratio = setting(s, "elliptical_dab_ratio").map_or(1.0, |v| v.0);
        b.tip_ratio = (1.0 / ratio).clamp(0.05, 1.0);
        b.tip_angle = setting(s, "elliptical_dab_angle").map_or(0.0, |v| v.0);
    }
    b.skipped = skipped;
    Ok(b)
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_a_pencil() {
        let j = br#"{"version":3,"settings":{"radius_logarithmic":{"base_value":1.0,"inputs":{"pressure":[[0,-0.5],[1,0.3]]}},
            "opaque":{"base_value":0.9,"inputs":{}},"hardness":{"base_value":0.95,"inputs":{}},
            "dabs_per_actual_radius":{"base_value":4.0,"inputs":{}},"eraser":{"base_value":0.0,"inputs":{}}}}"#;
        let b = super::load(j, "Pencil").unwrap();
        assert!((b.size - 2.0 * 1.3f32.exp()).abs() < 0.01, "{}", b.size);
        assert!(b.size_pressure.unwrap() < 0.5);
        assert!((b.density - 0.9).abs() < 1e-3 && (b.hardness - 0.95).abs() < 1e-3);
        assert!((b.spacing.unwrap() - 0.125).abs() < 1e-3);
        assert!(!b.erase);
    }
}
