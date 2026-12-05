//! Kulisse der 3D-Ansicht: Himmelskugel mit Horizont-Silhouetten und Nebelschleiern, Steinboden mit
//! weichem Rand, Hintergrund fürs Funk-Porträt. Alles prozedural (keine Bilddateien, keine Spieldaten),
//! eingefärbt mit der Klassenfarbe des Charakters.
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Farbe des Dunstes am Horizont: Nebel und Bodenrand laufen hier hinein, damit keine Kante zu sehen ist
pub const HORIZON: [f32; 3] = [0.024, 0.028, 0.029];

#[derive(Resource)]
pub struct Backdrop { pub sky: Handle<StandardMaterial>, pub portrait: Handle<StandardMaterial>, pub tint: [f32; 3] }

/// Eigene Kulisse (Himmel, Boden): wird ausgeblendet, sobald eine Szene aus der Charakterauswahl geladen ist
#[derive(Component)]
pub struct ProcScene;

/// Szene aus der Charakterauswahl je Volk (ChrRaces-ID) als Datei-ID im Spiel
pub fn glue_for_race(race: u32) -> Option<u32> {
    Some(match race {
        1 => 131948, 2 => 132003, 3 => 131940, 4 => 131993, 5 => 132035, 6 => 132046, 7 => 430171, 8 => 429097,
        10 => 131921, 11 => 131934, 95 | 96 => 8035354,
        _ => return None,
    })
}

// ------------------------------------------------------------------ Rauschen
fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13; h = h.wrapping_mul(0x5bd1_e995); h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}
fn smooth(t: f32) -> f32 { t * t * (3.0 - 2.0 * t) }
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Wertrauschen 3D, Ergebnis 0..1
fn noise3(x: f32, y: f32, z: f32) -> f32 {
    let (xi, yi, zi) = (x.floor() as i32, y.floor() as i32, z.floor() as i32);
    let (xf, yf, zf) = (smooth(x - x.floor()), smooth(y - y.floor()), smooth(z - z.floor()));
    let c = |dx, dy, dz| hash(xi + dx, yi + dy, zi + dz);
    let a = lerp(lerp(c(0, 0, 0), c(1, 0, 0), xf), lerp(c(0, 1, 0), c(1, 1, 0), xf), yf);
    let b = lerp(lerp(c(0, 0, 1), c(1, 0, 1), xf), lerp(c(0, 1, 1), c(1, 1, 1), xf), yf);
    lerp(a, b, zf)
}
fn fbm3(x: f32, y: f32, z: f32, oct: u32) -> f32 {
    let (mut s, mut amp, mut f, mut norm) = (0.0, 0.5, 1.0, 0.0);
    for _ in 0..oct { s += noise3(x * f, y * f, z * f) * amp; norm += amp; amp *= 0.5; f *= 2.03; }
    s / norm
}
/// kachelbares 2D-Rauschen (Periode p) für den Boden
fn noise2_tile(x: f32, y: f32, p: i32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (xf, yf) = (smooth(x - x.floor()), smooth(y - y.floor()));
    let c = |dx: i32, dy: i32| hash((xi + dx).rem_euclid(p), (yi + dy).rem_euclid(p), 7);
    lerp(lerp(c(0, 0), c(1, 0), xf), lerp(c(0, 1), c(1, 1), xf), yf)
}

fn image(w: u32, h: u32, px: Vec<u8>, repeat: bool) -> Image {
    let mut img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    if repeat {
        img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..ImageSamplerDescriptor::linear()
        });
    }
    img
}
fn to_u8(v: f32) -> u8 { (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8 }

// ------------------------------------------------------------------ Himmel
/// Rundum-Bild (equirektangulär): oben fast schwarz mit wenigen Sternen, darunter Nebelschleier in der
/// Klassenfarbe, am Horizont ein leuchtender Dunst und davor zwei Reihen Bergsilhouetten.
/// Waagerecht nahtlos (Rauschen auf dem Zylinder).
pub fn sky_image(tint: [f32; 3]) -> Image {
    let (w, h) = (2048usize, 1024usize);
    let texel = 1.0 / h as f32; // Höhe eines Pixels in "elev"
    let mut px = vec![0u8; w * h * 4];
    let ridge = |u: f32, seed: f32, scale: f32, oct: u32| -> f32 {
        let a = u * TAU;
        let n = fbm3(a.cos() * scale + seed, a.sin() * scale, seed * 3.1, oct);
        ((n - 0.3) / 0.7).max(0.0)
    };
    // Höhen (in "elev", 0.5 = senkrecht nach oben): fern höher und weicher, nah flacher und zackiger
    let far: Vec<f32> = (0..w).map(|x| 0.010 + ridge(x as f32 / w as f32, 11.0, 2.0, 4) * 0.065).collect();
    let near: Vec<f32> = (0..w).map(|x| 0.004 + ridge(x as f32 / w as f32, 37.0, 3.6, 6) * 0.035).collect();
    let haze = [HORIZON[0] + tint[0] * 0.022, HORIZON[1] + tint[1] * 0.022, HORIZON[2] + tint[2] * 0.022];
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32; // 0 oben, 1 unten
        let elev = 0.5 - v;                // > 0 über dem Horizont
        for x in 0..w {
            let u = x as f32 / w as f32;
            let a = u * TAU;
            let (cx, cz) = (a.cos(), a.sin());
            let mut c;
            if elev >= 0.0 {
                // Verlauf: Dunst am Horizont -> fast schwarz oben
                let t = (elev / 0.32).clamp(0.0, 1.0).powf(0.55);
                let top = [0.004, 0.005, 0.008];
                c = [lerp(haze[0], top[0], t), lerp(haze[1], top[1], t), lerp(haze[2], top[2], t)];
                // Leuchten direkt über dem Horizont (hinter den Bergen)
                let glow = (1.0 - (elev / 0.07).clamp(0.0, 1.0)).powf(2.0) * 0.6;
                for i in 0..3 { c[i] += tint[i] * glow * 0.05; }
                // Nebelschleier
                let n = fbm3(cx * 2.2, elev * 7.0 + 3.0, cz * 2.2, 5);
                let band = ((elev - 0.03) / 0.05).clamp(0.0, 1.0) * (1.0 - ((elev - 0.12) / 0.25).clamp(0.0, 1.0));
                let k = ((n - 0.47) * 3.0).clamp(0.0, 1.0).powf(1.5) * band;
                for i in 0..3 { c[i] += tint[i] * k * 0.075 + 0.008 * k; }
                // Sterne oben
                if elev > 0.1 {
                    let s = hash(x as i32, y as i32, 3);
                    if s > 0.9993 { let b = (s - 0.9993) / 0.0007 * 0.6 * ((elev - 0.1) / 0.15).clamp(0.0, 1.0); for ch in &mut c { *ch += b; } }
                }
                // Bergsilhouetten: fern im Dunst (etwas heller), nah dunkel; Kanten weich (Abdeckung je Pixel)
                let cov = |top: f32| ((top - elev) / texel + 0.5).clamp(0.0, 1.0);
                let kf = cov(far[x]);
                if kf > 0.0 { let d = 1.0 - (elev / far[x]).clamp(0.0, 1.0) * 0.25; let m = [haze[0] * 0.62 * d, haze[1] * 0.64 * d, haze[2] * 0.70 * d]; for i in 0..3 { c[i] = lerp(c[i], m[i], kf); } }
                let kn = cov(near[x]);
                if kn > 0.0 { let m = [haze[0] * 0.34, haze[1] * 0.35, haze[2] * 0.38]; for i in 0..3 { c[i] = lerp(c[i], m[i], kn); } }
            } else {
                // unter dem Horizont: dunkler Boden im Dunst (vom echten Boden meist verdeckt)
                let k = (-elev / 0.15).clamp(0.0, 1.0);
                c = [lerp(haze[0] * 0.34, 0.006, k), lerp(haze[1] * 0.35, 0.007, k), lerp(haze[2] * 0.38, 0.008, k)];
            }
            let i = (y * w + x) * 4;
            px[i] = to_u8(c[0]); px[i + 1] = to_u8(c[1]); px[i + 2] = to_u8(c[2]); px[i + 3] = 255;
        }
    }
    image(w as u32, h as u32, px, false)
}

// ------------------------------------------------------------------ Boden
/// Kachelbarer, dunkler Stein mit feinen Rissen
fn ground_image() -> Image {
    let n = 512usize;
    let mut px = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
            let mut v = 0.0; let mut amp = 0.5; let mut norm = 0.0;
            for o in 0..5 { let p = 8 << o; v += noise2_tile(fx * p as f32, fy * p as f32, p) * amp; norm += amp; amp *= 0.5; }
            v /= norm;
            // Platten: Rissmuster aus einem gröberen Rauschen
            let cell = noise2_tile(fx * 12.0, fy * 12.0, 12);
            let crack = (1.0 - ((cell - 0.5).abs() * 40.0).min(1.0)) * 0.5;
            let g = 0.030 + v * 0.035 - crack * 0.014;
            let i = (y * n + x) * 4;
            px[i] = to_u8(g * 0.95); px[i + 1] = to_u8(g); px[i + 2] = to_u8(g * 0.98); px[i + 3] = 255;
        }
    }
    image(n as u32, n as u32, px, true)
}

/// Bodenscheibe mit Vertexfarben: Mitte hell, nach außen in die Horizontfarbe (der Nebel macht den Rest)
fn ground_mesh(radius: f32, rings: usize, sectors: usize, uv_scale: f32) -> Mesh {
    let (mut pos, mut nrm, mut uv, mut col, mut idx) = (vec![], vec![], vec![], vec![], vec![]);
    for r in 0..=rings {
        let rr = radius * (r as f32 / rings as f32).powf(1.6);
        let fade = (rr / radius).powf(0.8);
        for s in 0..=sectors {
            let a = s as f32 / sectors as f32 * TAU;
            let (x, z) = (a.cos() * rr, a.sin() * rr);
            pos.push([x, 0.0, z]); nrm.push([0.0, 1.0, 0.0]);
            uv.push([x / radius * uv_scale, z / radius * uv_scale]);
            let k = 1.0 - fade * 0.85;
            col.push([k, k, k, 1.0]);
        }
    }
    let row = sectors as u32 + 1;
    for r in 0..rings as u32 { for s in 0..sectors as u32 {
        let (a, b, c, d) = (r * row + s, r * row + s + 1, (r + 1) * row + s, (r + 1) * row + s + 1);
        idx.extend([a, b, c, b, d, c]); // gegen den Uhrzeigersinn von oben gesehen: Vorderseite zeigt nach oben
    } }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx))
}

// ------------------------------------------------------------------ Funk-Porträt
/// Weicher Lichtfleck in der Klassenfarbe, nach außen dunkel (Hintergrund hinter dem Kopf)
pub fn portrait_image(tint: [f32; 3]) -> Image {
    let n = 256usize;
    let mut px = vec![0u8; n * n * 4];
    for y in 0..n { for x in 0..n {
        let (dx, dy) = (x as f32 / n as f32 - 0.55, y as f32 / n as f32 - 0.42);
        let d = (dx * dx + dy * dy).sqrt();
        let k = (1.0 - (d / 0.62).clamp(0.0, 1.0)).powf(1.8);
        let grain = (hash(x as i32, y as i32, 9) - 0.5) * 0.006;
        let c = [0.018 + tint[0] * 0.20 * k + grain, 0.020 + tint[1] * 0.20 * k + grain, 0.024 + tint[2] * 0.20 * k + grain];
        let i = (y * n + x) * 4;
        px[i] = to_u8(c[0]); px[i + 1] = to_u8(c[1]); px[i + 2] = to_u8(c[2]); px[i + 3] = 255;
    } }
    image(n as u32, n as u32, px, false)
}

/// Kulisse aufbauen. `portrait_at`: wo das Porträt-Double steht, `portrait_layer`: dessen Render-Ebene
pub fn setup(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, images: &mut Assets<Image>,
             portrait_at: Vec3, portrait_layer: bevy::camera::visibility::RenderLayers) {
    let tint = [0.35, 0.95, 0.3];
    if let Ok(path) = std::env::var("GROLLO_DUMP_SKY") { dump_png(&sky_image(tint), &path); }
    // Himmelskugel (von innen gesehen, unbeleuchtet, ohne Nebel)
    let sky = mats.add(StandardMaterial {
        base_color_texture: Some(images.add(sky_image(tint))), unlit: true, fog_enabled: false, cull_mode: Some(Face::Front), ..default()
    });
    // Bevys UV-Kugel hat die Pole auf der Z-Achse: um X drehen, damit oben (v = 0) wirklich oben ist
    commands.spawn((Mesh3d(meshes.add(Sphere::new(80.0).mesh().uv(96, 48))), MeshMaterial3d(sky.clone()),
        Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)), ProcScene));
    // Boden
    commands.spawn((Mesh3d(meshes.add(ground_mesh(26.0, 40, 96, 12.0))), MeshMaterial3d(mats.add(StandardMaterial {
        base_color_texture: Some(images.add(ground_image())), perceptual_roughness: 0.92, reflectance: 0.2, ..default()
    })), Transform::IDENTITY, ProcScene));
    // Hintergrund fürs Porträt: großes Bild hinter dem Kopf des Doubles
    let portrait = mats.add(StandardMaterial { base_color_texture: Some(images.add(portrait_image(tint))), unlit: true, fog_enabled: false, ..default() });
    commands.spawn((Mesh3d(meshes.add(Rectangle::new(3.2, 3.2))), MeshMaterial3d(portrait.clone()),
        Transform::from_translation(portrait_at + Vec3::new(0.0, 1.9, -1.1)), portrait_layer));
    commands.insert_resource(Backdrop { sky, portrait, tint });
}

/// Testhilfe: Bild als PNG schreiben
fn dump_png(img: &Image, path: &str) {
    let (w, h) = (img.width(), img.height());
    let Ok(f) = std::fs::File::create(path) else { return };
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    e.set_color(png::ColorType::Rgba);
    if let (Ok(mut wr), Some(data)) = (e.write_header(), img.data.as_ref()) { let _ = wr.write_image_data(data); }
}

/// Klassenfarbe übernehmen (Himmel und Porträt-Hintergrund neu einfärben)
pub fn set_tint(bd: &mut Backdrop, tint: [f32; 3], mats: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    if bd.tint == tint { return; }
    bd.tint = tint;
    if let Some(mut m) = mats.get_mut(&bd.sky) { m.base_color_texture = Some(images.add(sky_image(tint))); }
    if let Some(mut m) = mats.get_mut(&bd.portrait) { m.base_color_texture = Some(images.add(portrait_image(tint))); }
}

/// Nebelfarbe am Boden: genau die Farbe der nahen Bergkette, so verschwindet der Bodenrand im Hintergrund
pub fn fog_color(tint: [f32; 3]) -> Color {
    let haze = [HORIZON[0] + tint[0] * 0.022, HORIZON[1] + tint[1] * 0.022, HORIZON[2] + tint[2] * 0.022];
    Color::linear_rgb(haze[0] * 0.34, haze[1] * 0.35, haze[2] * 0.38)
}

/// Effekt- und Nebelfarbe je Klasse (Hexenmeister: Teufelsgrün statt Klassenviolett, passt zum Feuer)
pub fn class_tint(class_token: &str) -> [f32; 3] {
    match class_token {
        "WARLOCK" => [0.35, 0.95, 0.30],
        "WARRIOR" => [0.78, 0.61, 0.43], "PALADIN" => [0.96, 0.55, 0.73], "HUNTER" => [0.67, 0.83, 0.45],
        "ROGUE" => [1.00, 0.96, 0.41], "PRIEST" => [0.85, 0.88, 1.00], "SHAMAN" => [0.10, 0.50, 1.00],
        "MAGE" => [0.41, 0.80, 0.94], "DRUID" => [1.00, 0.49, 0.04],
        _ => [0.91, 0.69, 0.29],
    }
}
