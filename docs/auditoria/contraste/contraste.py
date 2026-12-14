# Contraste WCAG 2.x para Smart Organizer.
# Replica la paleta de src/ui/theme.rs y el algoritmo accent_pair/better_text.
# Uso: python contraste.py  ->  escribe resultado.md junto a este script.

import pathlib


def lum(rgb):
    def ch(v):
        v = v / 255.0
        return v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4

    r, g, b = rgb
    return 0.2126 * ch(r) + 0.7152 * ch(g) + 0.0722 * ch(b)


def contrast(a, b):
    la, lb = lum(a), lum(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


def hx(s):
    s = s.lstrip("#")
    return tuple(int(s[i : i + 2], 16) for i in (0, 2, 4))


def css(rgb):
    return "#%02x%02x%02x" % rgb


def mix(a, b, amount):
    return tuple(round(x + (y - x) * amount) for x, y in zip(a, b))


def accent_pair(fill_hex, dark):
    fill = hx(fill_hex)
    background = hx("#262626") if dark else hx("#efeff1")
    toward = (255, 255, 255) if dark else (0, 0, 0)
    text = fill
    for step in range(21):
        text = mix(fill, toward, step / 20.0)
        if contrast(text, background) >= 4.5:
            break
    return text


def better_text(fill):
    white, black = contrast(fill, (255, 255, 255)), contrast(fill, (0, 0, 0))
    return (255, 255, 255) if white >= black else (17, 17, 17)


def blend_over(fg, alpha, bg):
    return tuple(round(f * alpha + b * (1 - alpha)) for f, b in zip(fg, bg))


THEMES = {
    "oscuro": dict(bg="#171717", surface="#1f1f1f", alt="#262626", text="#e8e8e8",
                   muted="#a3a3a3", error="#f87171", success="#22c55e", border="#8a8a8a"),
    "claro": dict(bg="#f7f7f8", surface="#ffffff", alt="#efeff1", text="#171717",
                 muted="#525252", error="#b91c1c", success="#15803d", border="#737373"),
}
ACCENTS = {"azul": "#2563eb", "verde": "#15803d", "morado": "#6d28d9", "ambar": "#b45309"}

rows = []
fails = []


def check(theme, accent_name, pair, fg_hex, bg_hex, kind):
    ratio = contrast(hx(fg_hex), hx(bg_hex))
    need = 4.5 if kind == "texto" else 3.0
    ok = ratio >= need
    rows.append((theme, accent_name, pair, fg_hex, bg_hex, kind, ratio, "OK" if ok else "FALLO"))
    if not ok:
        fails.append((theme, accent_name, pair, fg_hex, bg_hex, ratio, need))
    return ratio


for tname, t in THEMES.items():
    dark = tname == "oscuro"
    for aname, ahex in ACCENTS.items():
        atext = css(accent_pair(ahex, dark))
        onacc = css(better_text(hx(ahex)))
        for pair, fg, bg in [
            ("texto/fondo", t["text"], t["bg"]),
            ("texto/superficie", t["text"], t["surface"]),
            ("texto/superficie-alt", t["text"], t["alt"]),
            ("secundario/fondo", t["muted"], t["bg"]),
            ("secundario/superficie", t["muted"], t["surface"]),
            ("secundario/sup-alt", t["muted"], t["alt"]),
            ("error/fondo", t["error"], t["bg"]),
            ("error/superficie", t["error"], t["surface"]),
            ("exito/fondo", t["success"], t["bg"]),
            ("exito/superficie", t["success"], t["surface"]),
            ("acento-texto/fondo", atext, t["bg"]),
            ("acento-texto/superficie", atext, t["surface"]),
            ("acento-texto/sup-alt", atext, t["alt"]),
        ]:
            check(tname, aname, pair, fg, bg, "texto")
        check(tname, aname, "sobre-acento/relleno", onacc, ahex, "texto")
        check(tname, aname, "relleno/fondo (componente)", ahex, t["bg"], "componente")
        check(tname, aname, "relleno/superficie (componente)", ahex, t["surface"], "componente")
        # El anillo de foco usa el tono derivado (correccion D.2), no el relleno.
        check(tname, aname, "foco=acento-derivado/fondo", atext, t["bg"], "componente")
        check(tname, aname, "foco=acento-derivado/superficie", atext, t["surface"], "componente")
        # Borde de 1 px del boton primario (mismo tono derivado).
        check(tname, aname, "borde-primario/fondo", atext, t["bg"], "componente")
    check(tname, "-", "borde-control/fondo", t["border"], t["bg"], "componente")
    check(tname, "-", "borde-control/superficie", t["border"], t["surface"], "componente")
    # hairline: border al 48/255 sobre superficie (separador decorativo)
    hl = blend_over(hx(t["border"]), 48 / 255, hx(t["surface"]))
    r = contrast(hl, hx(t["surface"]))
    rows.append((tname, "-", "hairline/superficie (decorativo)", css(hl), t["surface"],
                 "decorativo", r, "n/a"))

# Colores propios del concepto HTML (solo tema oscuro)
CONCEPT = [
    ("subtle #777/fondo", "#777777", "#171717", "texto"),
    ("subtle #777/superficie", "#777777", "#1f1f1f", "texto"),
    ("eyebrow #929292/fondo", "#929292", "#171717", "texto"),
    ("th #929292/superficie", "#929292", "#1f1f1f", "texto"),
    ("atajos #888/barra #191919", "#888888", "#191919", "texto"),
    ("separador #606060/fondo", "#606060", "#171717", "texto"),
    ("kicker #8b8b8b/fondo", "#8b8b8b", "#171717", "texto"),
    ("nav #b2b2b2/#191919", "#b2b2b2", "#191919", "texto"),
    ("nav-activa #f2f5fb/#202b3e", "#f2f5fb", "#202b3e", "texto"),
    ("icono-activo #8db8ff/#202b3e", "#8db8ff", "#202b3e", "componente"),
    ("ready-copia #aebed4/#1d2633", "#aebed4", "#1d2633", "texto"),
    ("ready-titulo #e6edf8/#1d2633", "#e6edf8", "#1d2633", "texto"),
    ("linea #343434/fondo", "#343434", "#171717", "componente"),
    ("linea-fuerte #555555/fondo", "#555555", "#171717", "componente"),
]
print("== Concepto (oscuro) ==")
for name, fg, bg, kind in CONCEPT:
    ratio = contrast(hx(fg), hx(bg))
    need = 4.5 if kind == "texto" else 3.0
    print(f"{name}: {ratio:.2f}:1 ({'OK' if ratio >= need else 'FALLO'} < {need})")
    rows.append(("concepto", "-", name, fg, bg, kind, ratio, "OK" if ratio >= need else "FALLO"))
    if ratio < need:
        fails.append(("concepto", "-", name, fg, bg, ratio, need))

print("\n== Acentos derivados (accent_pair) ==")
for tname, dark in (("oscuro", True), ("claro", False)):
    for aname, ahex in ACCENTS.items():
        at = accent_pair(ahex, dark)
        print(f"{tname}/{aname}: relleno {ahex} texto {css(at)} "
              f"sobre-acento {css(better_text(hx(ahex)))}")

# Propuesta: gris terciario minimo que pasa AA sobre superficie de cada tema
def gray(v):
    return (v, v, v)


dark_ter = next(v for v in range(0x77, 0x100) if contrast(gray(v), hx("#1f1f1f")) >= 4.6)
light_ter = next(v for v in range(0x8a, -1, -1) if contrast(gray(v), hx("#ffffff")) >= 4.6)
print(f"\nTerciario propuesto oscuro: #{dark_ter:02x}{dark_ter:02x}{dark_ter:02x} "
      f"({contrast(gray(dark_ter), hx('#1f1f1f')):.2f}:1 sobre #1f1f1f)")
print(f"Terciario propuesto claro:  #{light_ter:02x}{light_ter:02x}{light_ter:02x} "
      f"({contrast(gray(light_ter), hx('#ffffff')):.2f}:1 sobre #ffffff)")

out = pathlib.Path(__file__).with_name("resultado.md")
lines = [
    "# Contraste medido — Smart Organizer (script: contraste.py)",
    "",
    "Fórmula WCAG 2.x (misma que `theme.rs`). Texto normal ≥ 4,5:1; texto grande",
    "y componentes/foco ≥ 3:1. Los pares de texto de la app deben pasar 4,5:1.",
    "",
    f"Gris terciario propuesto: oscuro `#{dark_ter:02x}{dark_ter:02x}{dark_ter:02x}`, "
    f"claro `#{light_ter:02x}{light_ter:02x}{light_ter:02x}` (mínimo que supera 4,6:1 "
    "sobre la superficie de su tema; el `#777777` del concepto no llega).",
    "",
    "## Fallos",
    "",
    "| Tema | Acento | Par | Texto | Fondo | Ratio | Umbral |",
    "| --- | --- | --- | --- | --- | ---: | ---: |",
]
for f in fails:
    lines.append(f"| {f[0]} | {f[1]} | {f[2]} | {f[3]} | {f[4]} | {f[5]:.2f} | {f[6]} |")
lines += ["", "## Tabla completa", "",
          "| Tema | Acento | Par | Texto | Fondo | Tipo | Ratio | Estado |",
          "| --- | --- | --- | --- | --- | --- | ---: | --- |"]
for r in rows:
    lines.append(f"| {r[0]} | {r[1]} | {r[2]} | {r[3]} | {r[4]} | {r[5]} | {r[6]:.2f} | {r[7]} |")
lines += ["",
          "Nota: `hairline` es un separador decorativo (borde al 19 % sobre la",
          "superficie); no lleva información por sí solo y queda exento de umbral.",
          "El foco de teclado es el tono derivado del acento (correccion D.2:",
          "el relleno morado en oscuro no llegaba a 3:1); se mide como",
          "componente contra fondo y superficie. El borde de 1 px del boton",
          "primario usa ese mismo tono; los pares relleno/fondo se conservan",
          "como informacion (el relleno no es el unico identificador: hay",
          "texto encima y borde derivado)."]
out.write_text("\n".join(lines) + "\n", encoding="utf-8")
print(f"\nresultado.md: {len(rows)} pares, {len(fails)} fallos -> {out}")
