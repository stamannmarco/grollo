# Änderungen

## 0.11.0

**App**
- Neuer Tab „Ausrüstung“: zeigt pro Platz, was du tauschen solltest, wonach du im AH suchen kannst und welche Verzauberung drauf passt, mit Material. Für alle Klassen und Skillungen. Klick auf einen Namen kopiert ihn fürs AH.
- Verzauberungen zählen beim Vergleichen jetzt mit.

**Addon**
- Knopf „Grollo: AH scannen“ am Auktionshaus. Merkt sich Ausrüstung, die für dich besser ist, und Preise für Material. Geht alle 15 Minuten, gekauft wird nichts.

## 0.10.6

**App**
- Behoben: möglicher Absturz oder Hänger, wenn die App die Addon-Daten liest, während WoW sie noch schreibt (abgeschnittene Datei).
- Behoben: WoW-Ordner mit Umlauten im Pfad, den das Setup eingetragen hat, wurde von der App nicht gelesen.

**Setup**
- Prüft vor dem Installieren und Deinstallieren, ob Grollo noch läuft, und bittet darum, das Fenster zu schließen. Bisher konnte dabei unbemerkt die alte Version liegen bleiben.

**Texte**
- Viele Hinweise in App und Addon sind kürzer und klingen weniger nach Handbuch.

## 0.10.5

**Ausrüstungs-Bewertung neu (App und Addon, alle Klassen)**
- Behoben: Teile mit Zauberschaden als Anlege-Effekt wurden zu schlecht bewertet (z. B. Umhang mit "Heilung um bis zu 11 und Schaden um bis zu 4" zählte nur die Intelligenz). Grollo liest jetzt alle Werte der WoW-Schnittstelle und die Tooltip-Zeilen und nimmt je Wert den größeren Fund.
- Neu bewertet: Heilung, Mana und Gesundheit alle 5 Sek., Krit und Treffer (Nahkampf und Zauber getrennt), Distanz- und Gestalt-Angriffskraft, Verteidigung, Ausweichen, Parieren, Blocken, Zauberschaden je Schule, Fernkampf-DPS getrennt von Nahkampf- und Zauberstab-DPS.
- Gewichte je Klasse und Talentbaum (Baum mit den meisten Punkten). Bleiben Richtwerte und stehen in data/statweights.json.
- Was der Char nicht tragen kann, wird nicht vorgeschlagen: zuerst, was WoW im Tooltip rot markiert, sonst die Regeln des Originals (Waffenarten je Klasse, Kette und Platte erst ab 40, Schilde, Nebenhand nur mit Beidhändigkeit, Relikte).
- Tab Inventar zeigt bei jedem Upgrade die Begründung (welche Werte zählen, neu gegen alt).
- Die Meldung im Spiel richtet sich nicht mehr nach der Gegenstandsstufe, sondern nach denselben Gewichten wie die App (neue Datei Weights.lua, wird aus statweights.json erzeugt).

## 0.10.4

**App und Addon**
- Behoben: Reit-Tipp erschien trotz Teufelsross. Klassen-Reittiere stehen im Reittier-Journal und nicht im Zauberbuch; beide Tipp-Prüfungen schauen jetzt auch dort nach. Wer irgendein Reittier hat, bekommt keinen Reit-Tipp mehr.

**App**
- Behoben: Die App bot "Addon installieren" auch dann an, wenn im Spiel schon ein neueres Addon lag, und hat es damit auf ihre ältere mitgelieferte Version zurückgesetzt. Jetzt nur noch, wenn das mitgelieferte Addon fehlt oder neuer ist.

## 0.10.3

**Addon**
- Behoben: Meldung "Grollo wurde geblockt" (kam bei jedem Einloggen und Neuladen). Ursache war das Kampflog: Grollo hat für die Kills in Dungeons COMBAT_LOG_EVENT_UNFILTERED an- und abgemeldet, und das ist für Addons inzwischen gesperrt. Kills zählt Grollo jetzt überall über die EP-Meldungen; graue Gegner ohne EP zählen dadurch nicht mit.
- Test prüft, dass das Kampflog nie angemeldet wird.

## 0.10.2

**Addon**
- Behoben: Meldung "Grollo wurde geblockt" beim Händler. Plunder wird jetzt erst verkauft, wenn das Händlerfenster wirklich offen ist, in kurzen Runden und nur solange es offen bleibt.
- Verkaufen und Reparieren macht Grollo selbst. Ist das in Leatrix Plus auch an, weist Grollo einmal je Sitzung darauf hin, es dort auszuschalten. Umschalt beim Ansprechen des Händlers: diesmal nichts automatisch.
- Blockiert WoW trotzdem einmal etwas, nennt Grollo im Chat die betroffene Funktion und merkt sie sich für die Fehlersuche.
- Einstellungen aus Optionen > AddOns: Blizzards Fenster wird nicht mehr von Grollo geschlossen, das Grollo-Fenster liegt darüber.

Die App ist unverändert (0.10.1).

## 0.10.1

**App**
- Szene aus der Charakterauswahl: die Kamera bleibt auf der Blicklinie der Szene, damit keine Kulissenkanten, schwebenden Teile oder leeren Flächen mehr ins Bild kommen. Ziehen mit der Maus dreht jetzt den Char, das Mausrad zoomt hinein.
- Der Bildausschnitt richtet sich nach Volk und Fenstergröße; Völker, deren neue Modelle für die alten Szenen zu groß sind (z. B. Tauren), werden passend verkleinert.
- Leuchtender Kreis am Boden entfernt (war für alle Klassen aktiv).

## 0.10.0

**Gesamtpaket**
- Setup (`Grollo-Setup-x.y.z.exe`): WoW-Ordner wählen, App und Addon werden in einem Rutsch installiert, ohne Downloads und ohne Administratorrechte. Startmenü, Desktop-Verknüpfung, Deinstallation über Windows.
- Die exe bringt die C-Laufzeit mit, auf fremden PCs muss nichts nachinstalliert werden.

**Addon**
- Keine Abhängigkeiten mehr: kein LibDBIcon/LibStub, keine Daten aus ForeverXPbar oder ForeverDungeonJournal. Grollo erfasst selbst Spielzeit je Stufe, Kills, Quests und Tode je Sitzung sowie jeden Dungeon- und Raidlauf (Dauer, Kills, Bosse, EP, Gold, Tode).
- Neu für Stufe 60: Ruf aller Fraktionen, Raid-IDs, Währungen, PvP-Rang, Schlüssel und Onyxia-Zugang.
- Neu: Sammlung (Reittiere und Haustiere, gesammelt und fehlend mit Fundort).

**App**
- Kulisse wie in der Charakterauswahl: die Szene deines Volkes aus deiner WoW-Installation, mit Kamera, Licht und Bewegung der Szene; Begleiter steht auf seinem Platz in der Szene.
- Alle Völker und beide Geschlechter laufen, auch Himmelsgeborene. Jäger zeigen ihr Tier (ein typisches Modell je Tierfamilie).
- Neuer Tab Sammlung: alle Fraktionen mit Fortschritt, Reittiere und Haustiere (kontoweit) mit Suche, Liste der fehlenden samt Fundort, 3D-Vorschau jedes Reittiers und Haustiers neben dem Char.
- Neuer Tab Endgame: Raids und IDs, Onyxia-Zugang, Schlüssel, Ruf mit Hinweisen, Sparziel episches Reittier, Währungen, Legacy-Punkte über Berufe, Wochenquest, eigene Läufe, alle Chars mit Gold.
- Auf Stufe 60 zeigt die Kopfzeile Gold der letzten 7 Tage statt EP, die Sitzungen Gold pro Stunde.
- Neue Tipps für Stufe 55 bis 60 (episches Reiten, Wochenquest, Legacy-Punkte).

## 0.9.0 – erste öffentliche Version

**Addon**
- Neuer Name: **Grollo** (vorher ClaudeSnapshot). Die App installiert das neue Addon und entfernt das alte; gesammelte Daten (Lehrer, Rezepte, Aussehen, Sitzungen, Questpunkte) werden übernommen.
- Minimap-Button: Linksklick speichert die Daten für die App, Rechtsklick öffnet die Einstellungen, Punkt am Button zeigt ungespeicherte Änderungen. Arbeitet mit LibDBIcon und Button-Sammlern (Leatrix Plus, OneForAll) zusammen; Eintrag im Addon-Menü der Minimap.
- Einstellungsfenster mit Schaltern für Händler, Quests und Anzeige; Eintrag in Optionen → AddOns.
- Neu: Quests automatisch annehmen und abgeben (aus, bis du es einschaltest; Umschalt pausiert; keine Belohnungswahl, keine Quests, die Gold kosten).
- Neu: Reparatur über die Gildenbank.
- Werte werden sprachneutral gespeichert.
- Befehl `/grollo` statt `/claude`.

**App**
- Funk-Porträt mit eigener Figur: nur das Porträt spricht, die große Figur spielt weiter ihre Animation.
- Kulisse statt Schwarz: Himmel mit Nebelschleiern und Bergsilhouetten, Steinboden, Nebel am Horizont; Effekte in der Klassenfarbe; Seelensplitter nur noch beim Hexenmeister.
- Neues Erscheinungsbild: Logo, Schriften Inter und Cinzel, Kopfzeile mit Klassenfarbe, Geld und EP-Balken mit Erholung, neue Tabs, Etiketten für Hinweise, Haltbarkeitsbalken.
- Infofenster mit Version und Links, Programmsymbol.
- Verlauf ohne Browser-Dashboard: die App merkt sich Stufe und EP selbst.
- Ohne lesbare Spieldaten läuft die App weiter (ohne 3D).
- Texte überarbeitet (Umlaute, einheitliche Begriffe).
- Oberfläche auf Deutsch und Englisch: folgt der Spielsprache, umschaltbar im Infofenster. Tipp-Regeln haben dafür `text_en`.
- Keine festen Pfade mehr (Absturzbericht in `data\crash.log`).
