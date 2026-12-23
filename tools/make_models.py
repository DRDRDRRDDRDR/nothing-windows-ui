"""Regenerate models.json from the open-source ear-web project (GPL-3.0).

Its files are only read as text / JSON; nothing downloaded is executed.
Run:  python tools/make_models.py
"""
import json
import os
import re
import urllib.request

BASE = "https://raw.githubusercontent.com/radiance-project/ear-web/main/res/js/"
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "models.json")

# Per-model behaviour that ear-web keeps in code rather than in its config file.
LISTENING_MODE = {"B172", "B195", "B168", "B179", "B197", "B184", "B185", "B175", "B189"}
# Listening-mode models whose preset list we support: Dirac OPTEO / POP / Rock /
# Classical / Electronic / Enhance vocals / Custom.
EQ_CMF_MODE = {"B172", "B195", "B179", "B197"}
TAP_GESTURES = {"B168", "B172", "B175", "B179", "B184", "B185", "B189", "B193", "B195", "B197"}
CASE_GESTURES = {"B172": {"1": "g_case_single", "2": "g_case_double", "3": "g_case_triple", "7": "g_case_hold", "10": "g_rotate"},
                 "B195": {"1": "g_case_single", "2": "g_case_double", "3": "g_case_triple", "7": "g_case_hold", "10": "g_rotate"}}
TESTED = {"B162", "B181", "B193"}
EQ_CMF_VALUES = [
    {"value": 0, "label": "eq_dirac"}, {"value": 3, "label": "eq_pop"}, {"value": 1, "label": "eq_rock"},
    {"value": 5, "label": "eq_classical"}, {"value": 2, "label": "eq_electronic"}, {"value": 4, "label": "eq_vocals"},
    {"value": 6, "label": "eq_custom_chip", "custom": True},
]
CUSTOM_EQ_CMF = {"freqLow": 140.0, "qLow": 0.8, "freqPeak": 980.0, "qPeak": 0.7, "freqHigh": 6900.0, "qHigh": 1.0}
# CMF Buds Neo (B193) is not in ear-web's model list yet; its Fast Pair id and
# capabilities come from the Omega-Destroyer/PairFree B193 device report.
MANUAL_IDS = {"B9A055": "B193"}
MANUAL_MODELS = {
    "B193": {
        "name": "CMF Buds Neo", "single": False, "anc": 63, "fit": False, "bass_levels": 3,
        "dual": True, "dual_reboot": False, "hq": 0, "custom_eq": CUSTOM_EQ_CMF,
        "eq_presets": True, "listening_mode": True, "eq_values": EQ_CMF_VALUES, "spatial": 6,
        "gesture_style": "tap", "in_ear": False, "ring": "sides", "tested": True,
        "gestures": [
            {"device": dev, "button": 1, "type": t, "label": label, "ops": ops}
            for dev in (2, 3)
            for (t, label, ops) in [
                (2, "g_double", [2, 8, 9, 11, 1]), (3, "g_triple", [8, 9, 11, 1]),
                (7, "g_hold", [10, 11, 20, 21, 22, 1]), (9, "g_dhold", [18, 19, 11, 1]),
            ]
        ],
    }
}
THREE_STAGE_BASS = {"B189", "B186", "B195", "B197", "B193"}
NO_IN_EAR = {"B174", "B185", "B175", "B189", "B186", "B164", "B193"}
RING_ALL = {"B181"}
RING_SINGLE = {"B170", "B164", "B186", "B192"}

# Operations the UI has a translated label for.
KNOWN_OPS = {1, 2, 3, 8, 9, 10, 11, 17, 18, 19, 23, 29}


def get(name):
    return urllib.request.urlopen(BASE + name, timeout=60).read().decode()


def gesture_label(key):
    k = (key or "").lower()
    if "pinch_both" in k:
        return "g_both"
    if "rotate" in k:
        return "g_rotate"
    if "slider" in k:
        return "g_slider"
    if "double" in k and ("hold" in k or "hole" in k):
        return "g_dhold"
    if "hold" in k:
        return "g_hold"
    if "triple" in k:
        return "g_triple"
    if "double" in k:
        return "g_double"
    if "single" in k:
        return "g_single"
    return None


def gestures_of(config):
    found = []
    for group in (config.get("controls") or {}).get("earGestureGroups", []):
        for g in group.get("gestures", []):
            label = gesture_label(g.get("gestureNameKey"))
            if not g.get("isCustom") or not label:
                continue
            ops = []
            for og in g.get("operationGroups", []):
                for o in og.get("operations", []):
                    if o.get("isCustom") and o["operation"] in KNOWN_OPS and o["operation"] not in ops:
                        ops.append(o["operation"])
            if ops:
                found.append({"device": g.get("deviceType"), "button": g.get("button"),
                              "type": g["gesture"], "label": label, "ops": ops})
    return found


def retag_gestures(base, gestures):
    if base in CASE_GESTURES:
        for g in gestures:
            if g.get("device") == 4:
                g["label"] = CASE_GESTURES[base].get(str(g["type"]), g["label"])
    return gestures


def main():
    pairs = re.findall(r'"([0-9A-Fa-f]{6})":\s*\{\s*"name":\s*"([^"]+)",\s*"base":\s*"([^"]+)"', get("control.js"))
    ids = {k.upper(): base for k, _, base in sorted(pairs)}
    ids.update(MANUAL_IDS)
    names = {}
    for _, name, base in pairs:
        names.setdefault(base, name)
    for base, m in MANUAL_MODELS.items():
        names.setdefault(base, m["name"])
    configs = {m["id"]: m for m in json.loads(get("ear_config_file.json"))}
    models = {}
    for base, name in sorted(names.items()):
        if base in MANUAL_MODELS:
            models[base] = dict(MANUAL_MODELS[base])
            continue
        m = configs[base]
        c = m["configs"][-1]  # newest firmware's config
        listening = base in LISTENING_MODE
        uses_cmf_eq = base in EQ_CMF_MODE
        models[base] = {
            "name": name,
            "single": bool(m.get("single")),
            "anc": c.get("ancLevel") or 0,
            "fit": bool(c.get("earTipFitTest")),
            "bass_levels": (3 if base in THREE_STAGE_BASS else 5) if c.get("ultraBass") else 0,
            "dual": bool(c.get("dualConnection")),
            "dual_reboot": bool(c.get("dualConnectionReboot")),
            "hq": c.get("highQualityAudio") or 0,
            "custom_eq": c.get("customEQ") if (not listening or uses_cmf_eq or base == "B193") else None,
            "eq_presets": (not listening) or uses_cmf_eq,
            "listening_mode": listening,
            "in_ear": base not in NO_IN_EAR,
            "ring": "all" if base in RING_ALL else "single" if base in RING_SINGLE else "sides",
            "gestures": retag_gestures(base, gestures_of(c)),
        }
        if uses_cmf_eq:
            models[base]["eq_values"] = EQ_CMF_VALUES
        if c.get("spatialAudio"):
            models[base]["spatial"] = c.get("spatialAudio")
        if base in TAP_GESTURES:
            models[base]["gesture_style"] = "tap"
        if base in TESTED:
            models[base]["tested"] = True
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump({"ids": ids, "models": models}, f, indent=1, ensure_ascii=False)
    print(len(ids), "ids,", len(models), "models")


if __name__ == "__main__":
    main()
