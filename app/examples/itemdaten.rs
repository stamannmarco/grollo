//! Entwicklerhilfe: kopiert die Item- und Verzauberungstabellen und die Addon-Daten aus der eigenen
//! WoW-Installation nach data\probe (steht in .gitignore). Liest nur, schreibt nichts in den WoW-Ordner.
//! Aufruf: GROLLO_DATA=<Projekt>\data cargo run --release --example itemdaten
use grollo::{casc::Casc, profile};

const TABLES: &[(&str, u32)] = &[
    ("Item", 841626), ("ItemSparse", 1572924), ("ItemSearchName", 1273408), ("ItemEffect", 969941), ("ItemXItemEffect", 3177687),
    ("ItemSet", 1343609), ("ItemSetSpell", 1314689), ("ItemRandomProperties", 1237441), ("ItemRandomSuffix", 1237592),
    ("ItemClass", 1140189), ("ItemSubClass", 1261604), ("RandPropPoints", 1310245), ("CurvePoint", 892586), ("ContentTuning", 1962930),
    ("ItemDamageOneHand", 1277743), ("ItemDamageOneHandCaster", 1277739), ("ItemDamageTwoHand", 1277738), ("ItemDamageTwoHandCaster", 1277742),
    ("ItemDamageRanged", 6156256), ("ItemDamageWand", 6156258),
    ("ItemArmorTotal", 1283022), ("ItemArmorQuality", 1283021), ("ItemArmorShield", 1277741), ("ArmorLocation", 1284818),
    ("SpellItemEnchantment", 1362771), ("SpellEffect", 1140088), ("SpellName", 1990283), ("Spell", 1140089), ("SpellMisc", 1003144),
    ("SpellEquippedItems", 1140011), ("SpellReagents", 841946), ("SpellLevels", 1140079), ("SkillLine", 1240935), ("SkillLineAbility", 1266278),
];

fn main() {
    let data = profile::data_dir();
    let Some(wow) = profile::wow_dir() else { eprintln!("WoW-Ordner nicht gefunden (steht in data\\config.txt)"); std::process::exit(1) };
    let out = data.join("probe").join("db");
    std::fs::create_dir_all(&out).expect("Zielordner");
    println!("WoW:  {}\nZiel: {}\n", wow.display(), out.display());
    for c in profile::list_chars(&wow) {
        let f = out.join(format!("{}.lua", c.key()));
        match std::fs::copy(&c.file, &f) { Ok(n) => println!("Char  {:<28} {:>7} KB", c.key(), n / 1024), Err(e) => println!("Char  {:<28} {e}", c.key()) }
    }
    println!("\nÖffne Spieldaten, das dauert kurz ...");
    let casc = match Casc::open(&wow, "wowf", &data.join("community-listfile.csv"), &data.join("casc-cache")) {
        Ok(c) => c,
        Err(e) => { eprintln!("Spieldaten nicht lesbar: {e:#}"); std::process::exit(1) }
    };
    let mut log = format!("build={}\n", casc.build());
    let mut ok = 0;
    for (name, fdid) in TABLES {
        let line = match casc.read(*fdid).and_then(|d| Ok(std::fs::write(out.join(format!("{name}.db2")), &d).map(|_| d.len())?)) {
            Ok(n) => { ok += 1; format!("{name:<26} {:>7} KB", n / 1024) }
            Err(e) => format!("{name:<26} fehlt: {e:#}"),
        };
        println!("{line}");
        log += &format!("{line}\n");
    }
    let _ = std::fs::write(out.join("log.txt"), &log);
    println!("\nFertig, {ok} von {} Tabellen.", TABLES.len());
}
