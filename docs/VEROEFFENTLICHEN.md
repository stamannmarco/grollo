# Veröffentlichen: Schritt für Schritt

## 1. Einmalig auf GitHub

1. Neues, **öffentliches** Repository anlegen, z. B. `grollo` (ohne README, das ist schon da).
2. Lokal im Projektordner:
   ```powershell
   git remote add origin https://github.com/stamannmarco/grollo.git
   git push -u origin main
   ```
3. **Buy Me a Coffee** einrichten (buymeacoffee.com), dann an zwei Stellen den Namen eintragen:
   - `.github/FUNDING.yml` → `buy_me_a_coffee: stamannmarco` (zeigt den „Sponsor“-Knopf im Repo)
   - `README.md` → Link unter „Unterstützen“
4. Damit die App im Infofenster auf die Spendenseite verlinkt: in GitHub unter
   *Settings → Secrets and variables → Actions → Variables* die Variable
   `DONATE_URL` = `https://www.buymeacoffee.com/stamannmarco` anlegen. Den Link zur Projektseite
   setzt der Build automatisch.

## 2. Ein Release machen

1. Version in `app/Cargo.toml` **und** `addon/Grollo/Grollo.toc` erhöhen, `CHANGELOG.md` ergänzen.
2. Committen und einen Tag setzen:
   ```powershell
   git commit -am "Version 0.9.1"
   git tag v0.9.1
   git push --follow-tags
   ```
3. GitHub Actions baut die exe unter Windows, prüft das Addon, baut das Setup mit NSIS und hängt
   `Grollo-Setup-<Version>.exe` und `Grollo-<Version>-windows.zip` an ein neues Release.

Lokal geht das auch: [NSIS](https://nsis.sourceforge.io) installieren, dann `.\pack.ps1`. Ergebnis in `dist\`.

## 3. Screenshots fürs README

Die App kann sich selbst fotografieren (wartet bis alles geladen ist, speichert, beendet sich):

```powershell
$env:GROLLO_SHOT="docs\img\screenshot-uebersicht.png"; .\app\target\release\grollo.exe
$env:GROLLO_TAB="karte"; $env:GROLLO_SHOT="docs\img\screenshot-karte.png"; .\app\target\release\grollo.exe
```

Danach im README unter „Funktionen“ einbinden: `![Übersicht](docs/img/screenshot-uebersicht.png)`.

## 4. Optional: Addon auf CurseForge oder Wago

Das Addon läuft auch ohne App (Tipp-Fenster, Händler, Quest-Automatik). Wer es dort einstellt:
Ordner `addon/Grollo` zippen, Spielversion *WoW Forever* wählen, Link zur App ins Beschreibungsfeld.
Spendenlinks nur auf der Projektseite, nie im Addon selbst (Blizzard-Richtlinie: keine Spendenaufrufe im Spiel).

## Rechtliches in Kürze

- Spenden für ein kostenloses Fanprojekt sind üblich. Wichtig: nichts verkaufen, keine Funktionen hinter Bezahlung,
  keine Spendenaufrufe im Spiel, keine Spieldateien ins Repository, ins Zip oder ins Setup.
- Blizzards Rechts-FAQ erlaubt die Nutzung ihrer Inhalte für Fanprojekte nur nicht-kommerziell. Ob freiwillige Spenden
  dazu passen, sagt die FAQ nicht ausdrücklich. Im Zweifel bei Blizzard nachfragen; das ist keine Rechtsberatung.
- Screenshots im README zeigen Spielinhalte (Modelle, Kulissen). Das ist bei Fanseiten üblich, bleibt aber Blizzards Material.
- Der Hinweis „nicht mit Blizzard verbunden“ steht im README und im Infofenster der App.
