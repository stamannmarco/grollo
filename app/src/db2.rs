//! Leser fuer WDC5-Tabellen (DB2) mit Spaltennamen aus WoWDBDefs (.dbd).
#![allow(dead_code)]
use anyhow::{bail, Context, Result};
use std::collections::HashMap;

// ---------------------------------------------------------------- DBD (Spaltendefinitionen)
#[derive(Clone, Debug, PartialEq)]
pub enum Kind { Int, Float, Str }

#[derive(Clone, Debug)]
pub struct Col { pub name: String, pub kind: Kind, pub bits: u32, pub signed: bool, pub count: usize, pub is_id: bool, pub noninline: bool, pub relation: bool }

pub fn parse_dbd(text: &str, layout: u32) -> Result<Vec<Col>> {
    let mut kinds: HashMap<String, Kind> = HashMap::new();
    let mut lines = text.lines().map(|l| l.trim_end());
    // COLUMNS-Block
    for l in lines.by_ref() {
        if l == "COLUMNS" { continue; }
        if l.is_empty() { break; }
        let l = l.split("//").next().unwrap().trim();
        let (ty, name) = l.split_once(' ').context("DBD-Spalte")?;
        let name = name.trim().trim_end_matches('?').to_string();
        let k = if ty.starts_with("float") { Kind::Float } else if ty.starts_with("string") || ty.starts_with("locstring") { Kind::Str } else { Kind::Int };
        kinds.insert(name, k);
    }
    // Definitionsbloecke, den mit passendem LAYOUT suchen
    let want = format!("{:08X}", layout);
    let mut block: Vec<&str> = vec![];
    let rest: Vec<&str> = lines.collect();
    for chunk in rest.split(|l| l.trim().is_empty()) {
        let hit = chunk.iter().any(|l| l.starts_with("LAYOUT") && l[6..].split(',').any(|h| h.trim().eq_ignore_ascii_case(&want)));
        if hit { block = chunk.to_vec(); break; }
    }
    if block.is_empty() { bail!("kein DBD-Layout {want}"); }
    let mut cols = vec![];
    for l in block {
        if l.starts_with("LAYOUT") || l.starts_with("BUILD") || l.starts_with("COMMENT") { continue; }
        let mut s = l.split("//").next().unwrap().trim();
        let (mut is_id, mut noninline, mut relation) = (false, false, false);
        if s.starts_with('$') {
            let end = s[1..].find('$').context("DBD-Annotation")? + 1;
            for a in s[1..end].split(',') { match a { "id" => is_id = true, "noninline" => noninline = true, "relation" => relation = true, _ => {} } }
            s = &s[end + 1..];
        }
        let mut count = 1;
        if let Some(i) = s.find('[') { count = s[i + 1..s.find(']').unwrap()].parse()?; s = &s[..i]; }
        let (mut bits, mut signed) = (32, true);
        let name = if let Some(i) = s.find('<') {
            let spec = &s[i + 1..s.find('>').unwrap()];
            signed = !spec.starts_with('u');
            bits = spec.trim_start_matches('u').parse().unwrap_or(32);
            &s[..i]
        } else { s };
        let kind = kinds.get(name).cloned().unwrap_or(Kind::Int);
        cols.push(Col { name: name.to_string(), kind, bits, signed, count, is_id, noninline, relation });
    }
    Ok(cols)
}

// ---------------------------------------------------------------- WDC5
#[derive(Clone, Debug, PartialEq)]
pub enum Val { I(i64), F(f32), S(String), A(Vec<Val>) }
impl Val {
    pub fn i(&self) -> i64 { match self { Val::I(v) => *v, Val::F(f) => *f as i64, Val::A(a) => a.first().map(|v| v.i()).unwrap_or(0), _ => 0 } }
    pub fn f(&self) -> f32 { match self { Val::F(v) => *v, Val::I(v) => *v as f32, _ => 0.0 } }
    pub fn s(&self) -> &str { match self { Val::S(s) => s, _ => "" } }
    pub fn arr(&self) -> Vec<i64> { match self { Val::A(a) => a.iter().map(|v| v.i()).collect(), v => vec![v.i()] } }
    pub fn farr(&self) -> Vec<f32> { match self { Val::A(a) => a.iter().map(|v| v.f()).collect(), v => vec![v.f()] } }
}

pub struct Table {
    pub name: String,
    pub cols: Vec<Col>,
    pub col_ix: HashMap<String, usize>,
    pub rows: Vec<Vec<Val>>,
    pub ids: Vec<u32>,
    pub by_id: HashMap<u32, usize>,
}

impl Table {
    pub fn row(&self, id: u32) -> Option<Row<'_>> { self.by_id.get(&id).map(|&i| Row { t: self, i }) }
    pub fn iter(&self) -> impl Iterator<Item = Row<'_>> { (0..self.rows.len()).map(move |i| Row { t: self, i }) }
    pub fn len(&self) -> usize { self.rows.len() }
}

#[derive(Clone, Copy)]
pub struct Row<'a> { pub t: &'a Table, pub i: usize }
impl<'a> Row<'a> {
    pub fn id(&self) -> u32 { self.t.ids[self.i] }
    pub fn get(&self, c: &str) -> &'a Val {
        static NONE: Val = Val::I(0);
        match self.t.col_ix.get(c) { Some(&k) => &self.t.rows[self.i][k], None => &NONE }
    }
    pub fn i(&self, c: &str) -> i64 { self.get(c).i() }
    pub fn u(&self, c: &str) -> u32 { self.get(c).i() as u32 }
    pub fn f(&self, c: &str) -> f32 { self.get(c).f() }
    pub fn s(&self, c: &str) -> &'a str { self.get(c).s() }
    pub fn arr(&self, c: &str) -> Vec<i64> { self.get(c).arr() }
    pub fn farr(&self, c: &str) -> Vec<f32> { self.get(c).farr() }
}

struct FieldInfo { offset_bits: u32, size_bits: u32, extra: u32, storage: u32, v1: u32, v2: u32, v3: u32 }
struct Section { tact: u64, ofs: usize, records: usize, strings: usize, records_end: usize, id_list: usize, rel_size: usize, map_count: usize, copy_count: usize }

fn rd_u16(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o + 1]]) }
fn rd_u32(d: &[u8], o: usize) -> u32 { u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) }
fn rd_u64(d: &[u8], o: usize) -> u64 { u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) }
fn bits(d: &[u8], bitpos: usize, n: u32) -> u64 {
    if n == 0 { return 0; }
    let byte = bitpos / 8;
    let mut buf = [0u8; 16];
    let take = (d.len() - byte.min(d.len())).min(16);
    buf[..take].copy_from_slice(&d[byte..byte + take]);
    let v = u128::from_le_bytes(buf) >> (bitpos % 8);
    (v & ((1u128 << n) - 1)) as u64
}
fn cstr(d: &[u8], o: usize) -> String {
    if o >= d.len() { return String::new(); }
    let end = d[o..].iter().position(|&b| b == 0).map(|p| o + p).unwrap_or(d.len());
    String::from_utf8_lossy(&d[o..end]).into_owned()
}

pub fn layout_hash(d: &[u8]) -> Result<u32> {
    if d.len() < 204 || &d[..4] != b"WDC5" { bail!("keine WDC5-Datei"); }
    Ok(rd_u32(d, 4 + 4 + 128 + 20))
}

pub fn parse(name: &str, d: &[u8], dbd: &str) -> Result<Table> {
    if &d[..4] != b"WDC5" { bail!("{name}: keine WDC5-Datei ({:?})", String::from_utf8_lossy(&d[..4])); }
    let h = 4 + 4 + 128; // magic, version, build-string
    let record_count = rd_u32(d, h) as usize;
    let field_count = rd_u32(d, h + 4) as usize;
    let record_size = rd_u32(d, h + 8) as usize;
    let layout = rd_u32(d, h + 20);
    let flags = rd_u16(d, h + 36);
    let id_index = rd_u16(d, h + 38) as usize;
    let fsi_size = rd_u32(d, h + 52) as usize;
    let common_size = rd_u32(d, h + 56) as usize;
    let pallet_size = rd_u32(d, h + 60) as usize;
    let section_count = rd_u32(d, h + 64) as usize;
    let _ = record_count;
    let mut p = h + 68;
    let mut sections = vec![];
    for _ in 0..section_count {
        sections.push(Section { tact: rd_u64(d, p), ofs: rd_u32(d, p + 8) as usize, records: rd_u32(d, p + 12) as usize, strings: rd_u32(d, p + 16) as usize,
            records_end: rd_u32(d, p + 20) as usize, id_list: rd_u32(d, p + 24) as usize, rel_size: rd_u32(d, p + 28) as usize,
            map_count: rd_u32(d, p + 32) as usize, copy_count: rd_u32(d, p + 36) as usize });
        p += 40;
    }
    p += field_count * 4; // field_structure (Infos stehen auch in field_storage_info)
    let mut fis = vec![];
    for _ in 0..fsi_size / 24 {
        fis.push(FieldInfo { offset_bits: rd_u16(d, p) as u32, size_bits: rd_u16(d, p + 2) as u32, extra: rd_u32(d, p + 4), storage: rd_u32(d, p + 8),
            v1: rd_u32(d, p + 12), v2: rd_u32(d, p + 16), v3: rd_u32(d, p + 20) });
        p += 24;
    }
    let pallet = &d[p..p + pallet_size]; p += pallet_size;
    let common = &d[p..p + common_size];
    // Pallet- und Common-Bereiche je Feld
    let (mut pal_ofs, mut com_maps) = (vec![0usize; fis.len()], vec![HashMap::<u32, u32>::new(); fis.len()]);
    { let (mut pp, mut cp) = (0usize, 0usize);
      for (i, f) in fis.iter().enumerate() {
          match f.storage {
              3 | 4 => { pal_ofs[i] = pp; pp += f.extra as usize; }
              2 => { let n = f.extra as usize / 8; for k in 0..n { com_maps[i].insert(rd_u32(common, cp + k * 8), rd_u32(common, cp + k * 8 + 4)); } cp += f.extra as usize; }
              _ => {}
          }
      } }

    let cols = parse_dbd(dbd, layout).with_context(|| format!("{name}: Layout {:08X}", layout))?;
    let inline: Vec<usize> = (0..cols.len()).filter(|&i| !cols[i].noninline).collect();
    if inline.len() != fis.len() { bail!("{name}: DBD hat {} Inline-Spalten, Datei {} Felder", inline.len(), fis.len()); }
    let id_col = cols.iter().position(|c| c.is_id);
    let rel_col = cols.iter().position(|c| c.relation && c.noninline);

    let total_records: usize = sections.iter().map(|s| s.records).sum();
    let mut _string_base = 0usize; // Summe der Stringtabellen vorheriger Abschnitte
    let mut strings_all: Vec<u8> = vec![];
    // Stringtabellen aller Abschnitte zusammenhaengen (Offsets sind relativ zu diesem virtuellen Block)
    for s in &sections {
        if flags & 1 != 0 { continue; }
        let st = s.ofs + s.records * record_size;
        strings_all.extend_from_slice(&d[st..(st + s.strings).min(d.len())]);
    }
    let mut rows = vec![]; let mut ids = vec![];
    let mut global_index = 0usize;
    for s in &sections {
        let sparse = flags & 1 != 0;
        let rec_start = s.ofs;
        let mut q = if sparse { s.records_end } else { s.ofs + s.records * record_size + s.strings };
        let id_list: Vec<u32> = (0..s.id_list / 4).map(|k| rd_u32(d, q + k * 4)).collect(); q += s.id_list;
        let copies: Vec<(u32, u32)> = (0..s.copy_count).map(|k| (rd_u32(d, q + k * 8), rd_u32(d, q + k * 8 + 4))).collect(); q += s.copy_count * 8;
        let offset_map: Vec<(u32, u16)> = (0..s.map_count).map(|k| (rd_u32(d, q + k * 6), rd_u16(d, q + k * 6 + 4))).collect(); q += s.map_count * 6;
        let mut rel: HashMap<usize, u32> = HashMap::new();
        if s.rel_size > 0 {
            let n = rd_u32(d, q) as usize;
            for k in 0..n { rel.insert(rd_u32(d, q + 12 + k * 8 + 4) as usize, rd_u32(d, q + 12 + k * 8)); }
            q += s.rel_size;
        }
        let map_ids: Vec<u32> = (0..s.map_count).map(|k| rd_u32(d, q + k * 4)).collect();
        // verschluesselter Abschnitt ohne Schluessel: Daten sind Nullen -> ueberspringen
        let encrypted_empty = s.tact != 0 && id_list.iter().all(|&x| x == 0) && (s.id_list > 0 || s.records > 0) && d[rec_start..(rec_start + record_size.min(64) * s.records.min(4)).min(d.len())].iter().all(|&b| b == 0);
        if encrypted_empty { global_index += s.records; _string_base += s.strings; continue; }
        let mut copy_src: HashMap<u32, Vec<u32>> = HashMap::new();
        for (newid, old) in &copies { copy_src.entry(*old).or_default().push(*newid); }
        for r in 0..s.records {
            let (rec, rec_len) = if sparse {
                let (o, l) = offset_map.get(r).copied().unwrap_or((0, 0));
                (&d[o as usize..(o as usize + l as usize).min(d.len())], l as usize)
            } else {
                let o = rec_start + r * record_size;
                (&d[o..(o + record_size).min(d.len())], record_size)
            };
            let _ = rec_len;
            let mut row = vec![Val::I(0); cols.len()];
            let mut sparse_pos = 0usize;
            for (fi, &ci) in inline.iter().enumerate() {
                let c = &cols[ci]; let f = &fis[fi];
                let elem_bits = if c.kind == Kind::Int { c.bits } else { 32 };
                let mut vals: Vec<u64> = vec![];
                if sparse {
                    // sparse: Felder liegen hintereinander, Strings inline
                    for _ in 0..c.count {
                        if c.kind == Kind::Str { let s = cstr(rec, sparse_pos); sparse_pos += s.len() + 1; row[ci] = Val::S(s); }
                        else { let nb = (elem_bits / 8) as usize; let mut b = [0u8; 8]; b[..nb].copy_from_slice(&rec[sparse_pos..sparse_pos + nb]); vals.push(u64::from_le_bytes(b)); sparse_pos += nb; }
                    }
                    if c.kind == Kind::Str { continue; }
                } else {
                    match f.storage {
                        0 => for k in 0..c.count { vals.push(bits(rec, f.offset_bits as usize + k * elem_bits as usize, elem_bits)); },
                        1 | 5 => vals.push(bits(rec, f.offset_bits as usize, f.size_bits)),
                        2 => { let id = id_list.get(r).copied().unwrap_or(0); vals.push(*com_maps[fi].get(&id).unwrap_or(&f.v1) as u64); }
                        3 => { let ix = bits(rec, f.offset_bits as usize, f.size_bits) as usize; vals.push(rd_u32(pallet, pal_ofs[fi] + ix * 4) as u64); }
                        4 => { let ix = bits(rec, f.offset_bits as usize, f.size_bits) as usize; let n = f.v3 as usize;
                               for k in 0..n { vals.push(rd_u32(pallet, pal_ofs[fi] + (ix * n + k) * 4) as u64); } }
                        _ => vals.push(0),
                    }
                }
                let conv = |v: u64, k: usize| -> Val {
                    match c.kind {
                        Kind::Float => Val::F(f32::from_bits(v as u32)),
                        Kind::Str => {
                            // Offset relativ zur Feldposition im virtuellen Block [alle Records][alle Strings]
                            let field_byte = (f.offset_bits / 8) as usize + k * 4;
                            let pos = (global_index + r) * record_size + field_byte + v as u32 as usize;
                            let base = total_records * record_size;
                            Val::S(if v == 0 || pos < base { String::new() } else { cstr(&strings_all, pos - base) })
                        }
                        Kind::Int => {
                            let n = if f.storage == 1 || f.storage == 5 { f.size_bits } else { elem_bits };
                            if c.signed && n < 64 && (f.storage == 5 || f.storage == 0) && (v >> (n - 1)) & 1 == 1 { Val::I((v | !((1u64 << n) - 1)) as i64) }
                            else if c.signed && n == 32 { Val::I(v as u32 as i32 as i64) } else { Val::I(v as i64) }
                        }
                    }
                };
                row[ci] = if c.count > 1 || f.storage == 4 { Val::A(vals.iter().enumerate().map(|(k, &v)| conv(v, k)).collect()) } else { conv(*vals.first().unwrap_or(&0), 0) };
            }
            let id = if !id_list.is_empty() { id_list[r] } else if sparse && !map_ids.is_empty() { map_ids[r] } else {
                let fi = id_index; row.get(inline.get(fi).copied().unwrap_or(0)).map(|v| v.i() as u32).unwrap_or(0)
            };
            if let Some(ic) = id_col { row[ic] = Val::I(id as i64); }
            if let Some(rc) = rel_col { row[rc] = Val::I(*rel.get(&r).unwrap_or(&0) as i64); }
            if let Some(news) = copy_src.get(&id) {
                for &n in news { let mut c2 = row.clone(); if let Some(ic) = id_col { c2[ic] = Val::I(n as i64); } rows.push(c2); ids.push(n); }
            }
            rows.push(row); ids.push(id);
        }
        global_index += s.records;
        _string_base += s.strings;
    }
    let col_ix = cols.iter().enumerate().map(|(i, c)| (c.name.clone(), i)).collect();
    let by_id = ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
    Ok(Table { name: name.to_string(), cols, col_ix, rows, ids, by_id })
}
