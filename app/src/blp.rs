//! BLP2-Texturen (WoW) -> RGBA8. Unterstuetzt DXT1/3/5, Palette und unkomprimiertes BGRA.
use anyhow::{bail, Result};

#[derive(Clone)]
pub struct Rgba { pub w: u32, pub h: u32, pub px: Vec<u8> }

impl Rgba {
    pub fn new(w: u32, h: u32) -> Rgba { Rgba { w, h, px: vec![0; (w * h * 4) as usize] } }
    /// Bilinear abtasten, u/v in 0..1
    pub fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let x = (u * self.w as f32 - 0.5).clamp(0.0, self.w as f32 - 1.0);
        let y = (v * self.h as f32 - 0.5).clamp(0.0, self.h as f32 - 1.0);
        let (x0, y0) = (x.floor() as u32, y.floor() as u32);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let p = |x: u32, y: u32| { let i = ((y * self.w + x) * 4) as usize; [self.px[i] as f32, self.px[i + 1] as f32, self.px[i + 2] as f32, self.px[i + 3] as f32] };
        let (a, b, c, d) = (p(x0, y0), p(x1, y0), p(x0, y1), p(x1, y1));
        let mut o = [0.0; 4];
        for k in 0..4 { o[k] = (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy; }
        o
    }
}

pub fn decode(d: &[u8]) -> Result<Rgba> {
    if d.len() < 1172 || &d[..4] != b"BLP2" { bail!("keine BLP2-Datei"); }
    let enc = d[8];
    let alpha_bits = d[9];
    let pref = d[10];
    let w = u32::from_le_bytes(d[12..16].try_into()?);
    let h = u32::from_le_bytes(d[16..20].try_into()?);
    let ofs = u32::from_le_bytes(d[20..24].try_into()?) as usize;
    let size = u32::from_le_bytes(d[84..88].try_into()?) as usize;
    let mip = &d[ofs..(ofs + size).min(d.len())];
    let mut out = Rgba::new(w, h);
    match enc {
        2 => {
            let fmt = if alpha_bits <= 1 { texpresso::Format::Bc1 } else if pref == 7 { texpresso::Format::Bc3 } else { texpresso::Format::Bc2 };
            // texpresso braucht Bloecke fuer volle 4x4-Kacheln
            let (bw, bh) = (w.max(4) as usize, h.max(4) as usize);
            if bw == w as usize && bh == h as usize {
                fmt.decompress(mip, bw, bh, &mut out.px);
            } else {
                let mut tmp = vec![0u8; bw * bh * 4];
                fmt.decompress(mip, bw, bh, &mut tmp);
                for y in 0..h as usize { out.px[y * w as usize * 4..(y + 1) * w as usize * 4].copy_from_slice(&tmp[y * bw * 4..y * bw * 4 + w as usize * 4]); }
            }
            if alpha_bits == 0 { for p in out.px.chunks_exact_mut(4) { p[3] = 255; } }
        }
        1 => {
            let pal = &d[148..148 + 1024];
            let n = (w * h) as usize;
            for i in 0..n {
                let c = mip[i] as usize * 4;
                let a = match alpha_bits {
                    0 => 255,
                    1 => if (mip[n + i / 8] >> (i % 8)) & 1 == 1 { 255 } else { 0 },
                    4 => ((mip[n + i / 2] >> ((i % 2) * 4)) & 0xF) * 17,
                    _ => mip[n + i],
                };
                out.px[i * 4..i * 4 + 4].copy_from_slice(&[pal[c + 2], pal[c + 1], pal[c], a]);
            }
        }
        3 => for (i, p) in mip.chunks_exact(4).take((w * h) as usize).enumerate() { out.px[i * 4..i * 4 + 4].copy_from_slice(&[p[2], p[1], p[0], p[3]]); },
        e => bail!("BLP-Kodierung {e} nicht unterstuetzt"),
    }
    Ok(out)
}
