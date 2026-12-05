//! Unter Windows: Programmsymbol und Dateiinfos in die exe einbetten.
//! Fehlt das Windows-SDK (rc.exe), baut die App trotzdem, nur ohne Symbol.
fn main() {
    println!("cargo:rerun-if-changed=assets/grollo.ico");
    println!("cargo:rerun-if-env-changed=GROLLO_REPO_URL");
    println!("cargo:rerun-if-env-changed=GROLLO_DONATE_URL");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/grollo.ico")
        .set("ProductName", "Grollo")
        .set("FileDescription", "Grollo – Begleiter-App für WoW Forever")
        .set("LegalCopyright", "MIT-Lizenz");
    if let Err(e) = res.compile() { println!("cargo:warning=Programmsymbol nicht eingebettet: {e}"); }
}
