#!/usr/bin/env python3
"""Erzeugt addon/Grollo/Weights.lua aus data/statweights.json (gleiche Gewichte im Spiel und in der App).
Aufruf aus dem Projektordner: python tools/gen_weights.py"""
import json, os
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
data = json.load(open(os.path.join(root, "data", "statweights.json"), encoding="utf-8"))
out = ["-- Grollo: Gewichte für die Ausrüstungs-Bewertung. ERZEUGT aus data/statweights.json (tools/gen_weights.py), nicht von Hand ändern.",
       "local _, ns = ...", "ns.WEIGHTS = {"]
for cls in sorted(data["classes"]):
    specs = data["classes"][cls].get("specs", [])
    out.append(f"  {cls} = {{")
    for sp in specs:
        w = ", ".join(f"{k} = {v}" for k, v in sorted(sp["w"].items()))
        out.append(f"    {{ tree = {sp['tree']}, default = {'true' if sp.get('default') else 'false'}, w = {{ {w} }} }},")
    out.append("  },")
out.append("}")
open(os.path.join(root, "addon", "Grollo", "Weights.lua"), "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
print("Weights.lua geschrieben")
