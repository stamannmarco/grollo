//! Zonenkarten aus den Spieldaten: UiMapXMapArt (Karte -> Kunst) und UiMapArtTile (256er-Kacheln als BLP).
use crate::{blp::{self, Rgba}, casc::Casc, db2::{self, Table}};
use anyhow::{Context, Result};
use std::path::Path;

pub struct MapDb { tiles: Table, x_art: Table, overlays: Table, overlay_tiles: Table }

impl MapDb {
    pub fn load(c: &Casc, dbd_dir: &Path) -> Result<MapDb> {
        let t = |name: &str, fdid: u32| -> Result<Table> {
            let d = c.read(fdid).with_context(|| format!("{name} lesen"))?;
            let dbd = std::fs::read_to_string(dbd_dir.join(format!("{name}.dbd"))).with_context(|| format!("{name}.dbd fehlt"))?;
            db2::parse(name, &d, &dbd)
        };
        Ok(MapDb { tiles: t("UiMapArtTile", 1957210)?, x_art: t("UiMapXMapArt", 1957217)?,
            overlays: t("WorldMapOverlay", 1134579)?, overlay_tiles: t("WorldMapOverlayTile", 1957212)? })
    }
    /// Kunst-ID zu einer Karten-ID (erste Phase)
    pub fn art_for(&self, ui_map: u32) -> Option<u32> {
        self.x_art.iter().filter(|r| r.u("UiMapID") == ui_map).min_by_key(|r| r.i("PhaseID")).map(|r| r.u("UiMapArtID"))
    }
    /// Kacheln (Ebene 0) zusammensetzen und auf die sichtbare Fläche 1002x668 zuschneiden
    pub fn render(&self, c: &Casc, art: u32) -> Result<Rgba> {
        let tiles: Vec<_> = self.tiles.iter().filter(|r| r.u("UiMapArtID") == art && r.i("LayerIndex") == 0).collect();
        anyhow::ensure!(!tiles.is_empty(), "keine Kacheln für Kunst {art}");
        let mut dec = vec![];
        for r in &tiles { dec.push((r.i("RowIndex") as u32, r.i("ColIndex") as u32, blp::decode(&c.read(r.u("FileDataID"))?)?)); }
        let ts = dec[0].2.w;
        let cols = dec.iter().map(|d| d.1).max().unwrap() + 1;
        let rows = dec.iter().map(|d| d.0).max().unwrap() + 1;
        let (fw, fh) = (cols * ts, rows * ts);
        let (w, h) = if fw >= 1002 && fh >= 668 { (1002, 668) } else { (fw, fh) };
        let mut out = Rgba::new(w, h);
        for (row, col, img) in &dec {
            for y in 0..img.h.min(ts) {
                let oy = row * ts + y; if oy >= h { break; }
                for x in 0..img.w.min(ts) {
                    let ox = col * ts + x; if ox >= w { break; }
                    let s = ((y * img.w + x) * 4) as usize; let d = ((oy * w + ox) * 4) as usize;
                    out.px[d..d + 4].copy_from_slice(&img.px[s..s + 4]);
                }
            }
        }
        for p in out.px.chunks_exact_mut(4) { p[3] = 255; }
        // Gebiete (im Spiel die "aufgedeckten" Teile) als eigene Bildstücke darüberlegen – hier alle
        for ov in self.overlays.iter().filter(|r| r.u("UiMapArtID") == art) {
            let (ox, oy, ow, oh) = (ov.i("OffsetX"), ov.i("OffsetY"), ov.i("TextureWidth"), ov.i("TextureHeight"));
            for t in self.overlay_tiles.iter().filter(|t| t.u("WorldMapOverlayID") == ov.id() && t.i("LayerIndex") == 0) {
                let Ok(img) = c.read(t.u("FileDataID")).and_then(|d| blp::decode(&d)) else { continue };
                let (tx, ty) = (t.i("ColIndex") * 256, t.i("RowIndex") * 256);
                for y in 0..img.h as i64 {
                    if ty + y >= oh { break; }
                    let dy = oy + ty + y; if dy < 0 || dy >= h as i64 { continue; }
                    for x in 0..img.w as i64 {
                        if tx + x >= ow { break; }
                        let dx = ox + tx + x; if dx < 0 || dx >= w as i64 { continue; }
                        let s = ((y * img.w as i64 + x) * 4) as usize; let d = ((dy * w as i64 + dx) * 4) as usize;
                        let a = img.px[s + 3] as u32;
                        for k in 0..3 { out.px[d + k] = ((img.px[s + k] as u32 * a + out.px[d + k] as u32 * (255 - a)) / 255) as u8; }
                    }
                }
            }
        }
        Ok(out)
    }
}
