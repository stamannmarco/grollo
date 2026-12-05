//! Knochen-Animation für M2-Modelle: Spuren auswerten, Knochenmatrizen berechnen.
use crate::m2::{Model, Track};
use bevy::math::{Mat4, Quat, Vec3};

fn lerp_track3(t: &Track<[f32; 3]>, seq: usize, time: u32, global: &[u32], def: Vec3) -> Vec3 {
    let (s, time) = if t.global_seq >= 0 { (0, time % global.get(t.global_seq as usize).copied().filter(|&g| g > 0).unwrap_or(1)) } else { (seq, time) };
    let Some((ts, vs)) = t.per_seq.get(s) else { return def };
    if ts.is_empty() || vs.is_empty() { return def; }
    if ts.len() == 1 || time <= ts[0] { return Vec3::from(vs[0]); }
    let i = ts.partition_point(|&x| x <= time);
    if i >= ts.len() { return Vec3::from(*vs.last().unwrap()); }
    let (t0, t1) = (ts[i - 1], ts[i]);
    let f = if t1 > t0 { (time - t0) as f32 / (t1 - t0) as f32 } else { 0.0 };
    if t.interp == 0 { return Vec3::from(vs[i - 1]); }
    Vec3::from(vs[i - 1]).lerp(Vec3::from(vs[(i).min(vs.len() - 1)]), f)
}

fn lerp_rot(t: &Track<[f32; 4]>, seq: usize, time: u32, global: &[u32]) -> Quat {
    let (s, time) = if t.global_seq >= 0 { (0, time % global.get(t.global_seq as usize).copied().filter(|&g| g > 0).unwrap_or(1)) } else { (seq, time) };
    let q = |v: [f32; 4]| Quat::from_xyzw(v[0], v[1], v[2], v[3]).normalize();
    let Some((ts, vs)) = t.per_seq.get(s) else { return Quat::IDENTITY };
    if ts.is_empty() || vs.is_empty() { return Quat::IDENTITY; }
    if ts.len() == 1 || time <= ts[0] { return q(vs[0]); }
    let i = ts.partition_point(|&x| x <= time);
    if i >= ts.len() { return q(*vs.last().unwrap()); }
    let (t0, t1) = (ts[i - 1], ts[i]);
    let f = if t1 > t0 { (time - t0) as f32 / (t1 - t0) as f32 } else { 0.0 };
    if t.interp == 0 { return q(vs[i - 1]); }
    q(vs[i - 1]).slerp(q(vs[i.min(vs.len() - 1)]), f)
}

/// Index der Sequenz mit Animations-ID (Variante 0), Aliase werden aufgelöst
pub fn find_seq(m: &Model, anim_id: u16) -> Option<usize> {
    let mut i = m.sequences.iter().position(|s| s.id == anim_id && s.sub == 0)?;
    for _ in 0..8 { if m.sequences[i].flags & 0x40 != 0 { i = m.sequences[i].alias_next as usize; } else { break; } }
    Some(i)
}

/// Knochenmatrizen (Modellraum) für Sequenz `seq` zum Zeitpunkt `time_ms`
pub fn bone_matrices(m: &Model, seq: usize, time_ms: u32, global: &[u32]) -> Vec<Mat4> {
    let mut out: Vec<Mat4> = Vec::with_capacity(m.bones.len());
    for b in &m.bones {
        let p = Vec3::from(b.pivot);
        let tr = lerp_track3(&b.trans, seq, time_ms, global, Vec3::ZERO);
        let rot = lerp_rot(&b.rot, seq, time_ms, global);
        let sc = lerp_track3(&b.scale, seq, time_ms, global, Vec3::ONE);
        let local = Mat4::from_translation(p + tr) * Mat4::from_quat(rot) * Mat4::from_scale(sc) * Mat4::from_translation(-p);
        let world = if b.parent >= 0 && (b.parent as usize) < out.len() { out[b.parent as usize] * local } else { local };
        out.push(world);
    }
    out
}
