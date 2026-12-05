//! Eigener BLTE-Decoder (N/Z/4/F/E). Verschluesselte Bloecke mit unbekanntem Schluessel werden mit Nullen
//! gefuellt (so macht es auch der Spielclient) statt die ganze Datei abzulehnen.
use anyhow::{bail, Context, Result};
use casc_lib::blte::encryption::TactKeyStore;
use std::io::Read;

pub struct Stats { pub encrypted_missing: usize }

pub fn decode(data: &[u8], keys: &TactKeyStore, st: &mut Stats) -> Result<Vec<u8>> {
    if data.len() < 8 || &data[..4] != b"BLTE" { bail!("kein BLTE"); }
    let hsize = u32::from_be_bytes(data[4..8].try_into()?) as usize;
    let mut out = Vec::new();
    if hsize == 0 {
        block(&data[8..], None, 0, keys, &mut out, st)?;
        return Ok(out);
    }
    if data.len() < 12 { bail!("BLTE-Header zu kurz"); }
    let count = u32::from_be_bytes([0, data[9], data[10], data[11]]) as usize;
    let mut pos = hsize;
    for i in 0..count {
        let e = 12 + i * 24;
        let csize = u32::from_be_bytes(data[e..e + 4].try_into()?) as usize;
        let dsize = u32::from_be_bytes(data[e + 4..e + 8].try_into()?) as usize;
        let chunk = data.get(pos..pos + csize).context("BLTE-Block abgeschnitten")?;
        block(chunk, Some(dsize), i, keys, &mut out, st)?;
        pos += csize;
    }
    Ok(out)
}

fn block(b: &[u8], dsize: Option<usize>, idx: usize, keys: &TactKeyStore, out: &mut Vec<u8>, st: &mut Stats) -> Result<()> {
    let Some((&mode, rest)) = b.split_first() else { return Ok(()) };
    match mode {
        b'N' => out.extend_from_slice(rest),
        b'Z' => { flate2::read::ZlibDecoder::new(rest).read_to_end(out).context("zlib")?; }
        b'4' => {
            // 1 Byte Version, 8 Byte Groesse BE, 1 Byte Blockgroessen-Exponent, dann LZ4-Bloecke
            let size = u64::from_be_bytes(rest[1..9].try_into()?) as usize;
            out.extend(lz4_flex::block::decompress(&rest[10..], size).context("lz4")?);
        }
        b'F' => { let mut s = Stats { encrypted_missing: 0 }; out.extend(decode(rest, keys, &mut s)?); st.encrypted_missing += s.encrypted_missing; }
        b'E' => match decrypt(rest, idx, keys) {
            Some(plain) => block(&plain, dsize, idx, keys, out, st)?,
            None => { st.encrypted_missing += 1; out.resize(out.len() + dsize.unwrap_or(0), 0); }
        },
        m => bail!("unbekannter BLTE-Modus {:?}", m as char),
    }
    Ok(())
}

// E-Block: key_name_size(1)=8, key_name(8, LE), iv_size(1)=4, iv(4), typ(1) 'S' = Salsa20
fn decrypt(b: &[u8], idx: usize, keys: &TactKeyStore) -> Option<Vec<u8>> {
    if b.len() < 15 || b[0] != 8 { return None; }
    let name = u64::from_le_bytes(b[1..9].try_into().ok()?);
    let ivlen = b[9] as usize;
    if ivlen > 8 || b.len() < 11 + ivlen { return None; }
    let mut iv = [0u8; 8];
    iv[..ivlen].copy_from_slice(&b[10..10 + ivlen]);
    let typ = b[10 + ivlen];
    if typ != b'S' { return None; }
    let key = keys.get(name)?;
    for j in 0..4 { iv[j] ^= ((idx >> (j * 8)) & 0xff) as u8; }
    let mut data = b[11 + ivlen..].to_vec();
    salsa20_128(key, &iv, &mut data);
    Some(data)
}

fn salsa20_128(key: &[u8; 16], nonce: &[u8; 8], data: &mut [u8]) {
    const TAU: &[u8; 16] = b"expand 16-byte k";
    let w = |b: &[u8], i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let mut st = [0u32; 16];
    st[0] = w(TAU, 0); st[5] = w(TAU, 4); st[10] = w(TAU, 8); st[15] = w(TAU, 12);
    for i in 0..4 { st[1 + i] = w(key, i * 4); st[11 + i] = w(key, i * 4); }
    st[6] = w(nonce, 0); st[7] = w(nonce, 4);
    let mut counter: u64 = 0;
    for chunk in data.chunks_mut(64) {
        st[8] = counter as u32; st[9] = (counter >> 32) as u32;
        let mut x = st;
        for _ in 0..10 {
            macro_rules! qr { ($a:expr,$b:expr,$c:expr,$d:expr) => {
                x[$b] ^= x[$a].wrapping_add(x[$d]).rotate_left(7);
                x[$c] ^= x[$b].wrapping_add(x[$a]).rotate_left(9);
                x[$d] ^= x[$c].wrapping_add(x[$b]).rotate_left(13);
                x[$a] ^= x[$d].wrapping_add(x[$c]).rotate_left(18);
            }; }
            qr!(0, 4, 8, 12); qr!(5, 9, 13, 1); qr!(10, 14, 2, 6); qr!(15, 3, 7, 11);
            qr!(0, 1, 2, 3); qr!(5, 6, 7, 4); qr!(10, 11, 8, 9); qr!(15, 12, 13, 14);
        }
        let mut ks = [0u8; 64];
        for i in 0..16 { ks[i * 4..i * 4 + 4].copy_from_slice(&x[i].wrapping_add(st[i]).to_le_bytes()); }
        for (d, k) in chunk.iter_mut().zip(ks.iter()) { *d ^= k; }
        counter += 1;
    }
}
