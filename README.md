<p align="center">
  <img src="docs/img/banner.png" alt="Grollo – Begleiter-App für WoW Forever" width="100%">
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Download" src="https://img.shields.io/badge/Download-Windows%20Setup-e8b04a?style=for-the-badge"></a>
  <a href="LICENSE"><img alt="MIT-Lizenz" src="https://img.shields.io/badge/Lizenz-MIT-2c303a?style=for-the-badge"></a>
  <a href="#unterstuetzen"><img alt="Buy me a coffee" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-%E2%98%95-6fd36a?style=for-the-badge"></a>
</p>

**Grollo** läuft auf dem zweiten Monitor neben **WoW Forever**. Du siehst deinen Char in 3D und daneben, was gerade ansteht: Quests, Talente, bessere Ausrüstung, Berufe.

Grollo besteht aus zwei Teilen:

- **Die App** (Windows) ist das Fenster selbst.
- **Das Addon** holt die Daten aus dem Spiel. Nebenbei verkauft es Plunder, repariert und zeigt ein kleines Tipp-Fenster.

> Grollo ändert nichts an deinen Spieldateien und spielt nicht für dich.

<p align="center">
  <img src="docs/img/screenshot-uebersicht.jpg" alt="Grollo: Übersicht mit 3D-Charakter, Funk und Hinweisen" width="100%">
</p>

---

## Funktionen

| | |
|---|---|
| **3D-Charakter** | Dein Char mit seiner Ausrüstung vor der Kulisse aus der Charakterauswahl. Geht mit allen Völkern, auch Himmelsgeborenen. Dämon oder Jägertier steht daneben. Du kannst Sachen aus den Taschen anprobieren und ihn tanzen lassen. |
| **Funk** | Dein Char sagt dir unten im Bild, was ansteht: Klassenquest vergessen, Rüstung kaputt, Quest fertig. |
| **Hinweise & Tipps** | Leere Plätze, volle Taschen, alte Zauberränge auf den Leisten, neue Zauber beim Lehrer. Eigene Tipps kannst du in `data/tips/*.json` ergänzen. |
| **Talente** | Link aus dem Talentrechner von Warcraft Tavern einfügen, dann sagt dir Grollo bei jedem Punkt, wohin damit. |
| **Upgrades** | Findet in Taschen und Bank Sachen, die für deine Klasse und Skillung besser sind als das, was du anhast. Die Gewichtung ist geschätzt und steht in `data/statweights.json`, wenn du sie ändern willst. |
| **Ausrüstung** | Sagt dir pro Platz, was du bald tauschen solltest, wonach du im AH suchst und welche Verzauberung drauf passt, samt Mats. Im AH klickst du einmal auf „Grollo: AH scannen“, dann siehst du auch, was gerade angeboten wird und was es kostet. Geht für alle Klassen. |
| **Quests & Karte** | Questlog nach Gebiet und die Karte der Zone mit deinen Zielen. Graue Quests stehen extra. |
| **Berufe** | Was du als Nächstes herstellst und was du dafür einkaufen musst. |
| **Als Nächstes** | Talentplan, EP-Booster (Erholung, Essen, Schlafsack), neue Zauber, Dungeon-Planer mit Quests für die Vorbereitung. |
| **Sitzungen & Verlauf** | EP pro Stunde, auf 60 Gold pro Stunde. Dazu Kills, Tode, Zeit pro Stufe und deine Dungeon-Läufe. |
| **Sammlung** | Ruf, Reittiere und Haustiere. Bei dem, was dir fehlt, steht dabei, wo es das gibt. Ansehen kannst du alles in 3D. |
| **Endgame** | Raid-IDs, Onyxia-Zugang, Schlüssel, wichtiger Ruf, Gold fürs epische Reittier und deine anderen Chars. |
| **Deutsch & Englisch** | Die Oberfläche folgt der Sprache deines Spiels und lässt sich im Infofenster (ℹ oben rechts) umschalten. |

<p align="center">
  <img src="docs/img/screenshot-ausruestung.jpg" alt="Ausrüstung: was tauschen, wonach im AH suchen, welche Verzauberung drauf" width="100%"><br>
  <sub>Ausrüstung: was tauschen, wonach suchen, was drauf</sub>
</p>

<table>
  <tr>
    <td width="50%"><img src="docs/img/screenshot-sammlung.jpg" alt="Sammlung: Ruf, Reittiere und Haustiere, Reittier in 3D neben dem Char"></td>
    <td width="50%"><img src="docs/img/screenshot-endgame.jpg" alt="Endgame: Raids, Zugang, Schlüssel, Reittier, Ruf"></td>
  </tr>
  <tr>
    <td align="center"><sub>Sammlung mit 3D-Vorschau</sub></td>
    <td align="center"><sub>Endgame ab Stufe 60</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/img/screenshot-karte.jpg" alt="Karte mit Position und Questzielen"></td>
    <td width="50%"><img src="docs/img/screenshot-talente.jpg" alt="Talente: Build importieren, Plan und Bäume"></td>
  </tr>
  <tr>
    <td align="center"><sub>Karte</sub></td>
    <td align="center"><sub>Talente</sub></td>
  </tr>
</table>

<p align="center">
  <img src="docs/img/screenshot-voelker.jpg" alt="Jedes Volk vor der Kulisse seiner Charakterauswahl" width="100%"><br>
  <sub>Jedes Volk vor der Kulisse seiner Charakterauswahl, geladen aus der eigenen Installation</sub>
</p>

### Das Addon im Spiel

- **Minimap-Button:** Linksklick speichert die Daten für die App (WoW schreibt Addon-Daten nur beim Neuladen der Oberfläche oder beim Ausloggen auf die Platte). Rechtsklick öffnet die Einstellungen. Ein kleiner Punkt am Button zeigt, dass es Änderungen gibt, die die App noch nicht kennt.
- **Einstellungen:** Plunder verkaufen, automatisch reparieren (auch über die Gildenbank), Quests automatisch annehmen und abgeben (aus, bis du es einschaltest; Umschalt pausiert), Tipp-Fenster, Meldungen bei Stufenaufstieg und Upgrades.
- Braucht keine anderen Addons und keine Bibliotheken. Erscheint zusätzlich im Addon-Menü an der Minimap.
- Befehl: `/grollo` (Einstellungen), `/grollo speichern`, `/grollo tipps`, `/grollo hilfe`.

---

## Installation

1. `Grollo-Setup-x.y.z.exe` unter [Releases](../../releases/latest) herunterladen und starten.
2. Das Setup findet deinen WoW-Ordner meist selbst, sonst wählst du ihn aus (der Ordner mit `_forever_` darin). Es installiert die App (ohne Administratorrechte, im Benutzerprofil) und das Addon nach `_forever_\Interface\AddOns\Grollo`, legt Startmenü- und auf Wunsch Desktop-Verknüpfung an. Es lädt nichts nach.
3. Im Spiel einloggen und einmal auf den **Grollo-Button an der Minimap** klicken. Lief WoW während der Installation, erst das Spiel neu starten.
4. Grollo starten. Ab jetzt aktualisiert sich die App von selbst, sobald das Spiel speichert.

Deinstallieren geht über *Einstellungen → Apps*. Wer lieber ohne Setup arbeitet, nimmt das Zip aus dem Release: entpacken, `grollo.exe` starten, im Einrichtungsfenster **Installieren** klicken.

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

`pack.ps1` baut den Installer `dist\Grollo-Setup-<Version>.exe` (braucht [NSIS](https://nsis.sourceforge.io)) und ein Zip. Bei jedem Tag `v*` baut GitHub Actions beides und hängt es an ein Release (siehe `.github/workflows/release.yml`). Die exe enthält die C-Laufzeit (`app/.cargo/config.toml`), auf fremden PCs muss also nichts nachinstalliert werden.

Aufbau:

```
app/      Rust-App (Bevy für 3D, egui für die Oberfläche), liest CASC-Spieldaten, M2-Modelle, BLP-Texturen, DB2-Tabellen
addon/    WoW-Addon "Grollo" (Lua), sammelt die Daten für die App
installer/ NSIS-Skript für das Setup
data/     Tabellendefinitionen (WoWDBDefs), Tipp-Regeln, Gewichte, Dungeon-Vorbereitung
docs/     Logo, Banner, Screenshots
```

Für Tests ohne Spiel gibt es Umgebungsvariablen: `GROLLO_SNAPSHOT=<Pfad zu Grollo.lua>`, `GROLLO_SHOT=bild.png` (Screenshot nach dem Laden, dann beenden), `GROLLO_TAB=talente`, `GROLLO_ANIM=<id>`, `GROLLO_LANG=en`, `GROLLO_GLUE=0` (eigene Kulisse statt Charakterauswahl).

---

## Unterstützen

Grollo ist kostenlos und bleibt es. Wenn es dir beim Leveln hilft, freue ich mich über einen Kaffee:

<a href="https://www.buymeacoffee.com/stamannmarco"><img src="https://img.shields.io/badge/Buy%20me%20a%20coffee-%E2%98%95-6fd36a?style=for-the-badge" alt="Buy me a coffee"></a>

Fehler und Ideen gern als [Issue](../../issues).

---

## Rechtliches

World of Warcraft und Blizzard Entertainment sind Marken oder eingetragene Marken von Blizzard Entertainment, Inc. Grollo ist ein Fanprojekt und steht in keiner Verbindung zu Blizzard Entertainment.

Grollo liefert keine Spieldateien aus. Modelle, Texturen, Karten und die Kulissen der Charakterauswahl werden zur Laufzeit aus deiner eigenen, rechtmäßig installierten Kopie des Spiels gelesen. Das Addon hält sich an die [Richtlinien für Interface-Addons](https://us.forums.blizzard.com/en/wow/t/ui-add-on-development-policy/24534): kostenlos, offener Code, keine Werbung und keine Spendenaufrufe im Spiel.

Code: [MIT-Lizenz](LICENSE). Schriften: Inter und Cinzel unter der SIL Open Font License (`app/assets/fonts`). Tabellendefinitionen aus [WoWDBDefs](https://github.com/wowdev/WoWDBDefs).

---

<details>
<summary><b>English</b></summary>

**Grollo** is a companion window for **WoW Forever**: your character as a real 3D model read from your own WoW installation, plus hints, a talent planner, gear upgrades, quests with a zone map, professions, sessions and history.

- **App (Windows):** 3D character with gear, animations and class effects; a "radio" portrait reads hints aloud as text; tabs for overview, next steps, inventory, talents, professions, spells, quests, map, trainers, action bars, history and appearance.
- **Addon:** collects the data for the app, shows a small tips window, sells junk, repairs, optional quest auto-accept/turn-in. Minimap button: left-click saves data for the app (reloads the UI, the only way WoW writes addon data to disk), right-click opens settings. `/grollo`.

**Install:** download `Grollo-Setup-x.y.z.exe` from the latest release and run it. It finds your WoW folder (or lets you pick it), installs the app and the addon in one go and downloads nothing. Log in and click the Grollo minimap button once. The addon and the app follow your game language (German or English); the app language can be switched in the info window (ℹ, top right). No other addons or libraries needed. At level 60 the Endgame tab covers raids and lockouts, Onyxia attunement, keys, reputation, the epic mount goal, currencies, Legacy points and all your characters. The Gear tab tells you what to replace, what to search for on the AH and which enchant to use, for every class; the addon can scan the AH for real offers. The Collection tab lists all factions, your mounts and pets (with what is still missing) and shows any mount or pet in 3D next to your character.

Grollo only reads game data and never modifies game files. Not affiliated with Blizzard Entertainment. MIT licensed.

</details>
