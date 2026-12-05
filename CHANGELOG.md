# Änderungen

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
