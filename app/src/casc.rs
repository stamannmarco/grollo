//! Zugriff auf die lokale WoW-Forever-Installation (nur lesend).
//! Umgeht zwei Probleme von casc-lib 0.2.1: read_by_ckey ueberspringt den 30-Byte-Datenheader nicht,
//! und die Sprachauswahl nimmt die erste Variante statt einer lokal vorhandenen.
use crate::blte;
use anyhow::{bail, Result};
use casc_lib::extract::pipeline::{CascStorage, OpenConfig};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const DATA_HEADER: usize = 30;
const PREFERRED: [u32; 3] = [0x20 /*deDE*/, 0x2 /*enUS*/, 0x200 /*enGB*/];

pub struct Casc {
    st: Option<CascStorage>,
    /// FDID -> Content-Keys, bevorzugte Sprache zuerst
    root: HashMap<u32, Vec<[u8; 16]>>,
    /// Testhilfe: Dateien statt aus dem Spiel aus einem Ordner lesen (GROLLO_CASC_DIR, je Datei <FDID>)
    dir: Option<PathBuf>,
    /// Testhilfe: jede gelesene Datei zusätzlich in diesen Ordner schreiben (GROLLO_CASC_DUMP)
    dump: Option<PathBuf>,
}

impl Casc {
    pub fn open(install: &Path, product: &str, listfile: &Path, cache: &Path) -> Result<Casc> {
        if let Ok(d) = std::env::var("GROLLO_CASC_DIR") {
            return Ok(Casc { st: None, root: HashMap::new(), dir: Some(PathBuf::from(d)), dump: None });
        }
        let st = CascStorage::open(&OpenConfig {
            install_dir: install.into(),
            product: Some(product.into()),
            keyfile: None,
            // Namensliste nur, wenn vorhanden – gelesen wird ausschließlich über Datei-IDs
            listfile: listfile.exists().then(|| listfile.into()),
            output_dir: Some(cache.into()),
        })?;
        let mut tmp: HashMap<u32, Vec<(usize, [u8; 16])>> = HashMap::with_capacity(st.root.len());
        for (fdid, e) in st.root.iter_all() {
            let pref = PREFERRED.iter().position(|p| e.locale_flags.0 & p != 0).unwrap_or(99);
            tmp.entry(fdid).or_default().push((pref, e.ckey));
        }
        let root = tmp.into_iter().map(|(k, mut v)| { v.sort_by_key(|x| x.0); (k, v.into_iter().map(|x| x.1).collect()) }).collect();
        let dump = std::env::var("GROLLO_CASC_DUMP").ok().map(PathBuf::from);
        if let Some(d) = &dump { let _ = std::fs::create_dir_all(d); }
        Ok(Casc { st: Some(st), root, dir: None, dump })
    }

    pub fn build(&self) -> String { self.st.as_ref().map(|st| format!("{} ({})", st.build_info.version, st.build_info.product)).unwrap_or_else(|| "Testdateien".into()) }

    pub fn exists(&self, fdid: u32) -> bool {
        match &self.dir { Some(d) => d.join(fdid.to_string()).is_file(), None => self.root.contains_key(&fdid) }
    }

    pub fn read(&self, fdid: u32) -> Result<Vec<u8>> {
        if let Some(d) = &self.dir { return std::fs::read(d.join(fdid.to_string())).map_err(|e| anyhow::anyhow!("FDID {fdid} nicht im Testordner: {e}")); }
        let data = self.read_storage(fdid)?;
        if let Some(d) = &self.dump { let _ = std::fs::write(d.join(fdid.to_string()), &data); }
        Ok(data)
    }

    fn read_storage(&self, fdid: u32) -> Result<Vec<u8>> {
        let st = self.st.as_ref().ok_or_else(|| anyhow::anyhow!("keine Spieldaten geöffnet"))?;
        let Some(cands) = self.root.get(&fdid) else { bail!("FDID {fdid} nicht im Root") };
        let mut last = String::new();
        for ckey in cands {
            let Some(enc) = st.encoding.find_ekey(ckey) else { last = "keine Encoding-Zeile".into(); continue };
            for ek in &enc.ekeys {
                let Some(ix) = st.index.find(ek) else { last = format!("EKey {} nicht lokal", hex::encode(ek)); continue };
                let raw = st.data.read_raw(ix.archive_number, ix.archive_offset, ix.size)?;
                // neuere Archive: 30-Byte-Header vor BLTE, ältere: BLTE direkt
                let body = if raw.starts_with(b"BLTE") { raw } else if raw.len() > DATA_HEADER + 4 && &raw[DATA_HEADER..DATA_HEADER + 4] == b"BLTE" { &raw[DATA_HEADER..] } else { last = "kein BLTE an der Indexposition".into(); continue };
                let mut stats = blte::Stats { encrypted_missing: 0 };
                match blte::decode(body, &st.keystore, &mut stats) {
                    Ok(d) => return Ok(d),
                    Err(err) => last = err.to_string(),
                }
            }
        }
        bail!("FDID {fdid}: {last}")
    }
}
