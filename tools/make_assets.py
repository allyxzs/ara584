#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): o balcão da portaria
com painel de interfone, escaninhos de encomenda e livro de registro,
com os dados reais da demo. O GIF acende a lampadinha do interfone e
faz os pacotes aparecerem nos nichos."""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W, H = 820, 460
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"


def fonte(tam, bold=False):
    try:
        return ImageFont.truetype(SERIF_B if bold else SERIF, tam)
    except OSError:
        return ImageFont.load_default()


NICHOS = [
    ("apto 42", "caixa média", "há 5 dias", True),
    ("apto 17", "envelope grande", "há 1 dia", False),
    ("apto 63", "caixa pequena", "hoje", False),
    ("apto 28", "retirado", "", False),
]
VISITANTES = [
    ("Ana Beatriz → apto 42", "08:10–09:00 · saiu"),
    ("Maria do Carmo → apto 63", "desde 14:05 · dentro"),
    ("Lúcia Ferreira → apto 28", "desde 17:10 · dentro"),
]


def cena(t):
    """t em 0..1: lampadinha acende e pacotes surgem nos escaninhos."""
    img = Image.new("RGB", (W, H), (74, 66, 56))
    d = ImageDraw.Draw(img)
    for x in range(0, W, 92):
        d.line([x, 0, x, H], fill=(68, 60, 51), width=3)
    d.text((W // 2, 30), "ARA 584 — Portaria & Recepção", font=fonte(27, True),
           fill=(240, 231, 207), anchor="mm")
    d.text((W // 2, 56), "visitantes, encomendas e controle de entrada · 100% local",
           font=fonte(14), fill=(207, 195, 163), anchor="mm")
    # balcão de madeira
    d.rounded_rectangle([44, 76, 776, 424], 10, fill=(138, 109, 74),
                        outline=(79, 58, 28), width=3)
    # painel de interfone (metal escovado)
    d.rounded_rectangle([64, 96, 264, 404], 10, fill=(185, 188, 192),
                        outline=(110, 113, 118), width=3)
    for y in range(100, 402, 4):
        d.line([68, y, 260, y], fill=(168, 171, 176), width=1)
    d.text((164, 116), "INTERFONE", font=fonte(16, True), fill=(60, 63, 67), anchor="mm")
    d.ellipse([124, 132, 204, 182], fill=(143, 146, 151), outline=(110, 113, 118), width=2)
    for cx in range(140, 196, 14):
        for cy in range(144, 176, 12):
            d.ellipse([cx - 2, cy - 2, cx + 2, cy + 2], fill=(85, 88, 93))
    acesa = t >= 1.0 or (t > 0.3 and int(t * 11) % 2 == 0)  # lampadinha piscando
    if acesa:
        d.ellipse([146, 190, 182, 226], fill=(255, 207, 77))
    d.ellipse([154, 198, 174, 218], fill=(255, 207, 77) if acesa else (122, 45, 34),
              outline=(93, 32, 24), width=2)
    for i, apto in enumerate(["apto 42", "apto 17", "apto 63", "apto 28"]):
        x0 = 80 + (i % 2) * 96
        y0 = 236 + (i // 2) * 56
        d.rounded_rectangle([x0, y0, x0 + 84, y0 + 42], 6, fill=(232, 233, 234),
                            outline=(110, 113, 118), width=2)
        d.text((x0 + 42, y0 + 21), apto, font=fonte(14), fill=(51, 54, 58), anchor="mm")
    d.text((164, 372), "chamando apto 42…" if acesa else "toque um apartamento",
           font=fonte(13), fill=(60, 63, 67), anchor="mm")
    # escaninhos
    d.rounded_rectangle([284, 96, 756, 262], 8, fill=(110, 86, 54),
                        outline=(79, 58, 28), width=3)
    d.text((304, 116), "Escaninhos de encomenda", font=fonte(17, True),
           fill=(240, 231, 207))
    for i, (apto, desc, espera, antiga) in enumerate(NICHOS):
        x0 = 300 + i * 112
        d.rounded_rectangle([x0, 140, x0 + 100, 246], 4, fill=(46, 42, 34),
                            outline=(179, 64, 46) if antiga else (79, 58, 28),
                            width=3 if antiga else 2)
        d.rectangle([x0 + 8, 148, x0 + 72, 170], fill=(245, 237, 214))
        d.text((x0 + 40, 159), apto, font=fonte(12, True), fill=(79, 58, 28), anchor="mm")
        if desc != "retirado" and t * 4 > i:
            d.rectangle([x0 + 22, 182, x0 + 78, 216], fill=(200, 160, 106),
                        outline=(138, 109, 47), width=2)
            d.rectangle([x0 + 46, 182, x0 + 54, 216], fill=(168, 132, 63))
            d.text((x0 + 50, 230), espera, font=fonte(12, antiga),
                   fill=(255, 160, 140) if antiga else (232, 223, 200), anchor="mm")
        elif desc == "retirado":
            d.text((x0 + 50, 200), "vazio", font=fonte(13), fill=(138, 127, 99),
                   anchor="mm")
    # livro de registro
    d.rounded_rectangle([284, 278, 756, 404], 4, fill=(253, 248, 234),
                        outline=(79, 58, 28), width=2)
    for y in range(322, 400, 26):
        d.line([300, y, 740, y], fill=(227, 217, 189), width=1)
    d.line([318, 278, 318, 404], fill=(217, 160, 160), width=2)
    d.text((332, 294), "Livro de registro — 2 dentro · média 45,0 min",
           font=fonte(16, True), fill=(51, 48, 42))
    y = 326
    for nome, situacao in VISITANTES:
        d.text((332, y), nome, font=fonte(14), fill=(51, 48, 42))
        cor = (179, 64, 46) if "dentro" in situacao else (46, 111, 94)
        d.text((740, y), situacao, font=fonte(14, True), fill=cor, anchor="ra")
        y += 26
    d.text((W // 2, 442), "3 encomendas aguardando · 2 ocorrências abertas · 127.0.0.1:5840",
           font=fonte(13), fill=(207, 195, 163), anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    cena(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    quadros = [cena(i / 11) for i in range(12)]
    quadros[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("assets gerados: print.png, demo.gif (12 quadros)")


if __name__ == "__main__":
    main()
