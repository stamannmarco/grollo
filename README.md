<p align="center">
  <img src="docs/img/banner.png" alt="Grollo – Begleiter-App für WoW Forever" width="100%">
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Download" src="https://img.shields.io/badge/Download-Windows-e8b04a?style=for-the-badge"></a>
  <a href="LICENSE"><img alt="MIT-Lizenz" src="https://img.shields.io/badge/Lizenz-MIT-2c303a?style=for-the-badge"></a>
  <a href="#unterstuetzen"><img alt="Buy me a coffee" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-%E2%98%95-6fd36a?style=for-the-badge"></a>
</p>

**Grollo** ist ein Fenster neben dem Spiel: dein Charakter als echtes 3D-Modell aus deiner eigenen WoW-Installation, dazu alles, was du beim Leveln in **WoW Forever** wissen willst. Was fehlt noch, was lohnt sich, wo musst du hin.

Grollo besteht aus zwei Teilen:

- **Die App** (Windows) zeigt deinen Charakter in 3D mit Ausrüstung, Animationen und Klasseneffekten, daneben Hinweise, Talentplan, Upgrades, Quests mit Karte, Berufe, Sitzungen und Verlauf.
- **Das Addon** sammelt im Spiel die Daten für die App, zeigt ein kleines Tipp-Fenster, verkauft Plunder, repariert und hat einen Minimap-Button, mit dem du die Daten für die App speicherst.

> Grollo liest deine Spieldaten nur. Es verändert keine Spieldateien und spielt nicht für dich.

<p align="center">
  <img src="docs/img/screenshot-uebersicht.jpg" alt="Grollo: Übersicht mit 3D-Charakter, Funk und Hinweisen" width="100%">
</p>

---

## Funktionen

| | |
|---|---|
| **3D-Charakter** | Modell, Aussehen (wie beim Barbier) und Ausrüstung aus deiner WoW-Installation. 19 Animationen, drehen und zoomen mit der Maus. Gegenstände aus den Taschen kannst du im 3D-Bild anprobieren. |
| **Funk** | Ein Porträt deines Charakters liest dir Hinweise vor: fehlende Klassenquests, Reparatur, Quests zum Abgeben, nächster Talentpunkt. |
| **Hinweise & Tipps** | Leere Plätze, Haltbarkeit, volle Taschen, veraltete Ränge auf den Leisten, lernbare Zauber beim Lehrer, Reiten, Schlafsack. Tipps sind eigene Regeln in `data/tips/*.json` und lassen sich ohne Programmieren erweitern. |
| **Talente** | Build-Link aus dem Warcraft-Tavern-Talentrechner einfügen, Grollo plant die Reihenfolge der Punkte und zeigt die Bäume wie im Spiel. |
| **Upgrades** | Bewertet Gegenstände in Taschen und Bank mit Gewichten je Klasse (`data/statweights.json`) und markiert, was besser ist als dein angelegtes Teil. |
| **Quests & Karte** | Questlog nach Gebiet mit Schwierigkeitsfarbe, graue Quests zum Abbrechen, Zonenkarte aus den Spieldaten mit deiner Position und den Questzielen. |
| **Berufe** | Fortschritt, beste Rezepte zum Skillen, Route aus Guides und Einkaufsliste bis zur nächsten Grenze. |
| **Als Nächstes** | Talentplan, EP-Booster (Erholung, Essen, Schlafsack), neue Zauber, Dungeon-Planer mit Quests für die Vorbereitung. |
| **Sitzungen & Verlauf** | EP pro Stunde je Sitzung, Gold, Stufenverlauf. Optional mit Daten aus *ForeverXPbar* und *ForeverDungeonJournal*. |
| **Deutsch & Englisch** | Die Oberfläche folgt der Sprache deines Spiels und lässt sich im Infofenster (ℹ oben rechts) umschalten. |

<table>
  <tr>
    <td width="33%"><img src="docs/img/screenshot-als-naechstes.jpg" alt="Als Nächstes: Talentplan, EP-Booster, neue Zauber"></td>
    <td width="33%"><img src="docs/img/screenshot-karte.jpg" alt="Karte mit Position und Questzielen"></td>
    <td width="33%"><img src="docs/img/screenshot-talente.jpg" alt="Talente: Build importieren, Plan und Bäume"></td>
  </tr>
  <tr>
    <td align="center"><sub>Als Nächstes</sub></td>
    <td align="center"><sub>Karte</sub></td>
    <td align="center"><sub>Talente</sub></td>
  </tr>
</table>

### Das Addon im Spiel

- **Minimap-Button:** Linksklick speichert die Daten für die App (WoW schreibt Addon-Daten nur beim Neuladen der Oberfläche oder beim Ausloggen auf die Platte). Rechtsklick öffnet die Einstellungen. Ein kleiner Punkt am Button zeigt, dass es Änderungen gibt, die die App noch nicht kennt.
- **Einstellungen:** Plunder verkaufen, automatisch reparieren (auch über die Gildenbank), Quests automatisch annehmen und abgeben (aus, bis du es einschaltest; Umschalt pausiert), Tipp-Fenster, Meldungen bei Stufenaufstieg und Upgrades.
- Funktioniert mit Button-Sammlern wie Leatrix Plus und erscheint im Addon-Menü an der Minimap.
- Befehl: `/grollo` (Einstellungen), `/grollo speichern`, `/grollo tipps`, `/grollo hilfe`.

---

## Installation

1. Die neueste `Grollo-x.y.z-windows.zip` unter [Releases](../../releases/latest) herunterladen und entpacken, zum Beispiel nach `C:\Spiele\Grollo`.
2. `grollo.exe` starten. Grollo sucht deinen WoW-Ordner selbst. Findet es ihn nicht, trägst du ihn im Einrichtungsfenster ein.
3. Im Einrichtungsfenster auf **Installieren** klicken. Das kopiert das Addon nach `_forever_\Interface\AddOns\Grollo`.
4. Im Spiel einloggen und einmal auf den **Grollo-Button an der Minimap** klicken.
5. In der App **Neu laden**. Ab jetzt aktualisiert sich die App von selbst, sobald das Spiel speichert.

Windows meldet beim ersten Start eventuell „Der Computer wurde durch Windows geschützt“, weil die exe nicht signiert ist. Über *Weitere Informationen → Trotzdem ausführen* startest du sie. Der Quellcode liegt offen hier im Repository.

### Eigene Tipps

`data/tips/*.json` enthält Regeln mit Bedingungen (Klasse, Volk, Fraktion, Stufe, fehlender Zauber, Gegenstand, Fertigkeit). Die App liest die Dateien alle zehn Sekunden neu. Bitte nur geprüfte Infos mit Quelle eintragen, gern als Pull Request.

---

## Selbst bauen

Voraussetzung: [Rust](https://rustup.rs) (stable, Edition 2024) unter Windows.

```powershell
cd app
cargo run --release
```

`pack.ps1` baut ein fertiges Zip in `dist\`. Bei jedem Tag `v*` baut GitHub Actions das Zip automatisch und hängt es an ein Release (siehe `.github/workflows/release.yml`).

Aufbau:

```
app/      Rust-App (Bevy für 3D, egui für die Oberfläche), liest CASC-Spieldaten, M2-Modelle, BLP-Texturen, DB2-Tabellen
addon/    WoW-Addon "Grollo" (Lua), sammelt die Daten für die App
data/     Tabellendefinitionen (WoWDBDefs), Tipp-Regeln, Gewichte, Dungeon-Vorbereitung
docs/     Logo, Banner, Screenshots
```

Für Tests ohne Spiel gibt es Umgebungsvariablen: `GROLLO_SNAPSHOT=<Pfad zu Grollo.lua>`, `GROLLO_SHOT=bild.png` (Screenshot nach dem Laden, dann beenden), `GROLLO_TAB=talente`, `GROLLO_ANIM=<id>`, `GROLLO_LANG=en`.

---

## Unterstützen

Grollo ist kostenlos und bleibt es. Wenn es dir beim Leveln hilft, freue ich mich über einen Kaffee:

<a href="https://www.buymeacoffee.com/DEIN-NAME"><img src="https://img.shields.io/badge/Buy%20me%20a%20coffee-%E2%98%95-6fd36a?style=for-the-badge" alt="Buy me a coffee"></a>

Fehler und Ideen gern als [Issue](../../issues).

---

## Rechtliches

World of Warcraft und Blizzard Entertainment sind Marken oder eingetragene Marken von Blizzard Entertainment, Inc. Grollo ist ein Fanprojekt und steht in keiner Verbindung zu Blizzard Entertainment.

Grollo liefert keine Spieldateien aus. Modelle, Texturen und Karten werden zur Laufzeit aus deiner eigenen, rechtmäßig installierten Kopie des Spiels gelesen. Das Addon hält sich an die [Richtlinien für Interface-Addons](https://us.forums.blizzard.com/en/wow/t/ui-add-on-development-policy/24534): kostenlos, offener Code, keine Werbung und keine Spendenaufrufe im Spiel.

Code: [MIT-Lizenz](LICENSE). Schriften: Inter und Cinzel unter der SIL Open Font License (`app/assets/fonts`). Tabellendefinitionen aus [WoWDBDefs](https://github.com/wowdev/WoWDBDefs).

---

<details>
<summary><b>English</b></summary>

**Grollo** is a companion window for **WoW Forever**: your character as a real 3D model read from your own WoW installation, plus hints, a talent planner, gear upgrades, quests with a zone map, professions, sessions and history.

- **App (Windows):** 3D character with gear, animations and class effects; a "radio" portrait reads hints aloud as text; tabs for overview, next steps, inventory, talents, professions, spells, quests, map, trainers, action bars, history and appearance.
- **Addon:** collects the data for the app, shows a small tips window, sells junk, repairs, optional quest auto-accept/turn-in. Minimap button: left-click saves data for the app (reloads the UI, the only way WoW writes addon data to disk), right-click opens settings. `/grollo`.

**Install:** download the latest release zip, unzip, run `grollo.exe`, click *Install* in the setup window, log in and click the Grollo minimap button once. The addon and the app follow your game language (German or English); the app language can be switched in the info window (ℹ, top right).

Grollo only reads game data and never modifies game files. Not affiliated with Blizzard Entertainment. MIT licensed.

</details>
