"""Writes nil-dj 0.3.0's real tab panels (build_tab), and its Settings panel (build_settings),
for nil's tests. Run with nil-dj's Python: generate.py <out dir>."""
import json, sys
from nil_dj.dj import IndexStatus, Playlist, Track
from nil_dj.panel import View, build_settings, build_tab

out = sys.argv[1]
ready = IndexStatus(indexed=8, pending=0)
def t(artist, album, title):
    return Track(path=f"/music/{artist}/{album}/{title}.flac", title=title, artist=artist,
                 album=album, duration_s=300.0, format="FLAC 16/44.1")
prompt = "rainy evening, slow piano"
result = Playlist(tracks=[t("Miles Davis", "Kind of Blue", "Blue in Green"),
                          t("Miles Davis", "Kind of Blue", "Flamenco Sketches"),
                          t("Radiohead", "Kid A", "Everything in Its Right Place")],
                  total_s=900.0, title="Rainy evening", name=prompt)
views = {
    "ready": View(status=ready, model_state="ready", prompt=prompt, result=result),
    "ready-radio": View(status=ready, model_state="ready", prompt=prompt, result=result, radio_on=True),
    "empty": View(status=ready, model_state="not loaded"),
    "model-loading": View(status=ready, model_state="loading", prompt=prompt),
    "not-indexed": View(status=IndexStatus(indexed=0, pending=8), model_state="not loaded"),
    "no-matches": View(status=ready, model_state="ready", prompt="polka on a harpsichord",
                       result=Playlist(tracks=[], total_s=0.0, title="", name="polka on a harpsichord")),
}
for name, v in views.items():
    with open(f"{out}/{name}.json", "w") as f:
        json.dump(build_tab(v), f, indent=1, ensure_ascii=False)
        f.write("\n")
with open(f"{out}/settings.json", "w") as f:
    json.dump(build_settings(views["ready"]), f, indent=1, ensure_ascii=False)
    f.write("\n")
