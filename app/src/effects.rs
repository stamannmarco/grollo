//! Effekte rund um den Charakter: aufsteigende Funken und Glut an der Hand in der
//! Klassenfarbe (Hexenmeister: Teufelsgrün). Nur Hexenmeister bekommen kreisende Seelensplitter.
//! Alles leuchtend (emissive), damit der Bloom greift.
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Component)] pub struct Shard { pub k: usize }
#[derive(Component)] pub struct Spark { vel: Vec3, life: f32, max: f32 }
#[derive(Component)] pub struct HandFire;
/// Effekte nur in der großen Ansicht, nicht im Funk-Porträt
pub const FX_LAYER: bevy::camera::visibility::RenderLayers = bevy::camera::visibility::RenderLayers::layer(1);

#[derive(Resource)]
pub struct Fx {
    pub shards: usize, pub shard_mesh: Handle<Mesh>, pub shard_mat: Handle<StandardMaterial>, pub hand_pos: Vec3, pub hand_valid: bool, pub casting: bool,
    spark_mat: Handle<StandardMaterial>, tint: [f32; 3],
}

impl Fx {
    /// Effekte in eine Farbe tauchen (Klassenfarbe); hell genug, dass der Bloom leuchtet
    pub fn set_tint(&mut self, tint: [f32; 3], mats: &mut Assets<StandardMaterial>) {
        if self.tint == tint { return; }
        self.tint = tint;
        let [r, g, b] = tint;
        if let Some(mut m) = mats.get_mut(&self.spark_mat) { m.base_color = Color::LinearRgba(LinearRgba::rgb(r * 8.0 + 0.3, g * 8.0 + 0.3, b * 8.0 + 0.3)); }
    }
}

fn rng(seed: &mut u32) -> f32 { *seed ^= *seed << 13; *seed ^= *seed >> 17; *seed ^= *seed << 5; (*seed as f32) / (u32::MAX as f32) }

fn octahedron() -> Mesh {
    let v = [Vec3::Y, -Vec3::Y, Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z];
    let faces = [(0, 2, 4), (0, 4, 3), (0, 3, 5), (0, 5, 2), (1, 4, 2), (1, 3, 4), (1, 5, 3), (1, 2, 5)];
    let (mut pos, mut nrm) = (vec![], vec![]);
    for (a, b, c) in faces {
        let (pa, pb, pc) = (v[a] * Vec3::new(0.5, 1.0, 0.5), v[b] * Vec3::new(0.5, 1.0, 0.5), v[c] * Vec3::new(0.5, 1.0, 0.5));
        let n = (pb - pa).cross(pc - pa).normalize();
        for p in [pa, pb, pc] { pos.push(<[f32; 3]>::from(p)); nrm.push(<[f32; 3]>::from(n)); }
    }
    let idx: Vec<u32> = (0..pos.len() as u32).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm).with_inserted_indices(Indices::U32(idx))
}

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let spark_mesh = meshes.add(Sphere::new(0.011).mesh().ico(1).unwrap());
    let spark_mat = mats.add(StandardMaterial { base_color: Color::LinearRgba(LinearRgba::rgb(2.0, 9.0, 1.2)), unlit: true, fog_enabled: false, ..default() });
    let mut seed = 12345u32;
    for _ in 0..80 {
        let max = 1.6 + rng(&mut seed) * 2.0;
        commands.spawn((Mesh3d(spark_mesh.clone()), MeshMaterial3d(spark_mat.clone()), Transform::from_xyz(0.0, -5.0, 0.0),
            Spark { vel: Vec3::ZERO, life: rng(&mut seed) * max, max }, FX_LAYER));
    }
    commands.spawn((PointLight { intensity: 0.0, color: Color::srgb(0.4, 1.0, 0.3), range: 3.0, shadow_maps_enabled: false, ..default() }, Transform::default(), HandFire, FX_LAYER));
    commands.insert_resource(Fx {
        shards: 0, hand_pos: Vec3::ZERO, hand_valid: false, casting: false, spark_mat: spark_mat.clone(), tint: [0.35, 0.95, 0.3],
        shard_mesh: meshes.add(octahedron()),
        shard_mat: mats.add(StandardMaterial { base_color: Color::srgb(0.5, 0.2, 0.8), emissive: LinearRgba::rgb(4.0, 1.2, 9.0), perceptual_roughness: 0.2, ..default() }),
    });
}

/// Seelensplitter-Anzahl angleichen (Entities erzeugen/entfernen)
pub fn sync_shards(mut commands: Commands, fx: Res<Fx>, q: Query<(Entity, &Shard)>) {
    if !fx.is_changed() { return; }
    for (e, s) in &q { if s.k >= fx.shards { commands.entity(e).despawn(); } }
    let have = q.iter().filter(|(_, s)| s.k < fx.shards).count();
    for k in have..fx.shards { commands.spawn((Mesh3d(fx.shard_mesh.clone()), MeshMaterial3d(fx.shard_mat.clone()), Transform::from_scale(Vec3::splat(0.06)), Shard { k }, FX_LAYER)); }
}

pub fn animate(time: Res<Time>, fx: Res<Fx>,
               mut shards: Query<(&Shard, &mut Transform), Without<Spark>>,
               mut sparks: Query<(&mut Spark, &mut Transform), Without<Shard>>,
               mut fire: Query<(&mut PointLight, &mut Transform), (With<HandFire>, Without<Shard>, Without<Spark>)>) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.1);
    let n = fx.shards.max(1) as f32;
    for (s, mut tr) in &mut shards {
        let a = s.k as f32 / n * TAU + t * 0.55;
        tr.translation = Vec3::new(a.cos() * 0.85, 1.05 + (t * 1.7 + s.k as f32).sin() * 0.06, a.sin() * 0.85);
        tr.rotation = Quat::from_rotation_y(t * 2.0 + s.k as f32) * Quat::from_rotation_z(0.25);
    }
    let mut seed = (t * 1000.0) as u32 | 1;
    for (mut sp, mut tr) in &mut sparks {
        sp.life += dt;
        if sp.life >= sp.max {
            // neu rund um die Füße oder (ein Teil) an der Hand
            let from_hand = fx.hand_valid && rng(&mut seed) < if fx.casting { 0.75 } else { 0.18 };
            let a = rng(&mut seed) * TAU;
            let r = 0.75 + rng(&mut seed) * 0.45;
            tr.translation = if from_hand { fx.hand_pos + Vec3::new(rng(&mut seed) - 0.5, rng(&mut seed) - 0.5, rng(&mut seed) - 0.5) * 0.08 } else { Vec3::new(a.cos() * r, 0.03, a.sin() * r) };
            sp.vel = if from_hand { Vec3::new(rng(&mut seed) - 0.5, 0.6 + rng(&mut seed), rng(&mut seed) - 0.5) * 0.35 } else { Vec3::new(0.0, 0.25 + rng(&mut seed) * 0.45, 0.0) };
            sp.max = if from_hand { 0.6 + rng(&mut seed) * 0.6 } else { 1.6 + rng(&mut seed) * 2.2 };
            sp.life = 0.0;
        }
        let k = sp.life / sp.max;
        let p = tr.translation;
        tr.translation += sp.vel * dt + Vec3::new((t * 2.0 + p.y * 7.0).sin(), 0.0, (t * 1.7 + p.y * 5.0).cos()) * dt * 0.06;
        tr.scale = Vec3::splat((1.0 - k) * (0.6 + (t * 9.0 + p.x * 30.0).sin().abs() * 0.6));
    }
    for (mut l, mut tr) in &mut fire {
        l.intensity = if fx.hand_valid { 9000.0 * (0.75 + 0.25 * (t * 13.0).sin() * (t * 7.3).cos()) } else { 0.0 };
        l.color = Color::srgb(0.25 + fx.tint[0] * 0.75, 0.25 + fx.tint[1] * 0.75, 0.25 + fx.tint[2] * 0.75);
        tr.translation = fx.hand_pos;
    }
}
