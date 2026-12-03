"""wedget 앱 아이콘(W+g 필기체 모노그램) 생성기. 실행: python app/assets/icon/make_icon.py
1) 크기별 SVG(lg/md/sm) → 2) Edge 헤드리스로 크기마다 투명 PNG → 3) PNG를 담은 wedget.ico → 4) rc.exe로 wedget.res.
새 파이썬 패키지 없이 표준 라이브러리만. Edge와 Windows SDK(rc.exe)는 이 PC에 있는 것을 쓴다.

획: 뾰족 펜 흉내. 중심선을 촘촘히 찍으며 아래로 내려갈수록 굵게, 올라갈수록 머리카락처럼 가늘게.
찍은 원을 한 path로 합쳐서(같은 방향 원 → nonzero 합집합) 가장자리가 한 번만 안티앨리어싱된다."""
import glob, math, pathlib, re, struct, subprocess, tempfile

HERE = pathlib.Path(__file__).resolve().parent

# 256 격자 중심선. W의 오른팔이 꼭대기에서 아치로 넘어가 g 몸통으로 내려앉고, g 꼬리는 W 밑을 밑줄로 쓸어 간다.
CORE = (
    "M42 80 C46 66 56 60 64 66 "          # 들어가는 머리카락 획
    "C70 92 76 132 82 164 "               # 첫 내리긋기
    "C92 136 104 108 116 88 "             # 가운데 꼭지로 올라감
    "C122 112 128 140 136 164 "           # 둘째 내리긋기
    "C148 132 160 100 174 72 "            # 오른팔을 끝까지 올림
    "C180 60 198 60 202 76 "              # 꼭대기에서 아치로 넘어감
    "C205 90 202 104 190 108 "            # g 몸통 꼭대기로 내려앉음
    "C178 112 170 124 170 136 "           # 몸통 왼쪽
    "C170 152 186 160 198 152 "           # 몸통 아래
    "C208 145 212 130 214 110 "           # 오른쪽 옆으로 올라감
    "C216 150 214 186 204 204 "           # 꼬리 내리긋기
)
# 밑줄은 둥글게 돌아 거의 수평으로 가늘게 빠진다(끝을 올리면 웃는 입처럼, 곧게 꺾으면 자로 그은 것처럼 보인다).
SWASH = "C200 220 186 230 156 231 C124 232 88 230 50 226"
SHORT = "C196 216 178 220 164 210"        # 작은 크기: 밑줄 없이 꼬리만 말아 올림

# 크기별 굵기(광학 크기): 작을수록 머리카락 획을 굵혀야 사라지지 않는다.
VARIANTS = {
    "lg": dict(thick=17, hair=6),
    "md": dict(thick=20, hair=8.5),
    "sm": dict(thick=28, hair=15, short=True, scale=1.08, cx=136, cy=132),
}
SIZES = {16: "sm", 20: "sm", 24: "sm", 32: "sm", 40: "md", 48: "md", 64: "md", 256: "lg"}


def parse(d):
    toks = re.findall(r"[MC]|-?\d+(?:\.\d+)?", d)
    segs, i, cur = [], 0, None
    while i < len(toks):
        if toks[i] == "M":
            cur = (float(toks[i + 1]), float(toks[i + 2])); i += 3
            continue
        if toks[i] == "C":
            i += 1
        p = [float(x) for x in toks[i:i + 6]]; i += 6
        segs.append((cur, (p[0], p[1]), (p[2], p[3]), (p[4], p[5]))); cur = (p[4], p[5])
    return segs


def bez(s, t):
    (x0, y0), (x1, y1), (x2, y2), (x3, y3) = s
    u = 1 - t
    return (u*u*u*x0 + 3*u*u*t*x1 + 3*u*t*t*x2 + t*t*t*x3,
            u*u*u*y0 + 3*u*u*t*y1 + 3*u*t*t*y2 + t*t*t*y3)


def samples(d, step=0.35):
    pts = []
    for s in parse(d):
        acc = [bez(s, 0)]
        for k in range(1, 401):
            p = bez(s, k / 400)
            if math.dist(p, acc[-1]) >= step:
                acc.append(p)
        pts.extend(acc)
    return pts


def stroke(d, thick, hair, axis=(0.22, 1.0), taper=40):
    n_ax = math.hypot(*axis); ax = (axis[0] / n_ax, axis[1] / n_ax)
    pts = samples(d)
    w = []
    for i in range(len(pts)):
        a, b = pts[max(i - 3, 0)], pts[min(i + 3, len(pts) - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        s = max(0.0, (dx * ax[0] + dy * ax[1]) / (math.hypot(dx, dy) or 1))  # 아래로 갈수록 1
        s = s * s * (3 - 2 * s)
        w.append(hair + (thick - hair) * s)
    for _ in range(3):  # 펜 압력은 갑자기 변하지 않는다
        w = [sum(w[max(i - 12, 0):i + 13]) / len(w[max(i - 12, 0):i + 13]) for i in range(len(w))]
    n = len(w)
    for i in range(min(taper, n // 2)):  # 시작과 끝을 가늘게 빼기
        f = 0.25 + 0.75 * (i / taper)
        w[i] *= f; w[n - 1 - i] *= f
    out = []
    for (x, y), wd in zip(pts, w):
        r = wd / 2
        out.append(f"M{x-r:.2f} {y:.2f}a{r:.2f} {r:.2f} 0 1 0 {2*r:.2f} 0a{r:.2f} {r:.2f} 0 1 0 {-2*r:.2f} 0")
    return "".join(out)


DEFS = ('<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#2a2a2c"/><stop offset="1" stop-color="#070707"/></linearGradient>'
        '<linearGradient id="ink" gradientUnits="userSpaceOnUse" x1="0" y1="50" x2="0" y2="230">'
        '<stop offset="0" stop-color="#fbf7f0"/><stop offset="1" stop-color="#d8c39f"/></linearGradient>')


def icon_svg(thick, hair, short=False, scale=0.94, skew=-8, cx=134, cy=142):
    d = stroke(CORE + (SHORT if short else SWASH), thick, hair)
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">'
            f'<defs>{DEFS}</defs>'
            '<rect x="8" y="8" width="240" height="240" rx="58" fill="url(#bg)"/>'
            '<rect x="9.5" y="9.5" width="237" height="237" rx="56.5" fill="none" stroke="#fff" stroke-opacity=".14" stroke-width="3"/>'
            f'<g transform="translate(128 128) scale({scale}) skewX({skew}) translate({-cx} {-cy})">'
            f'<path d="{d}" fill="url(#ink)"/></g></svg>')


def find(patterns, what):
    for pat in patterns:
        hits = sorted(glob.glob(pat))
        if hits:
            return hits[-1]
    raise SystemExit(f"{what}을(를) 찾지 못했다: {patterns}")


def render_png(edge, svg, size, out):
    """Edge 헤드리스로 SVG를 정확한 크기의 투명 PNG로(브라우저가 그 크기에서 직접 벡터를 그림)."""
    with tempfile.TemporaryDirectory() as tmp:
        page = pathlib.Path(tmp) / "r.html"
        page.write_text('<!DOCTYPE html><html><body style="margin:0;background:transparent">'
                        f'<img src="{svg.as_uri()}" width="{size}" height="{size}" style="display:block"></body></html>',
                        encoding="utf-8")
        subprocess.run([edge, "--headless=new", "--disable-gpu", "--hide-scrollbars",
                        "--default-background-color=00000000", f"--window-size={size},{size}",
                        f"--user-data-dir={tmp}\\profile", f"--screenshot={out}", page.as_uri()],
                       check=True, capture_output=True)
    data = out.read_bytes()
    w, h = struct.unpack(">II", data[16:24])
    assert data[:8] == b"\x89PNG\r\n\x1a\n" and (w, h) == (size, size), f"{out}: {w}x{h}"
    return data


def pack_ico(pngs):
    """PNG 조각을 그대로 담은 ICO(Vista 이후 지원). 256은 크기 칸에 0으로 적는다."""
    offset = 6 + 16 * len(pngs)
    entries, blobs = b"", b""
    for size, data in pngs:
        b = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", b, b, 0, 0, 1, 32, len(data), offset)
        offset += len(data); blobs += data
    return struct.pack("<HHH", 0, 1, len(pngs)) + entries + blobs


def main():
    edge = find([r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
                 r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"], "Edge")
    svgs = {}
    for k, kw in VARIANTS.items():
        svgs[k] = HERE / f"wedget-{k}.svg"
        svgs[k].write_text(icon_svg(**kw), encoding="utf-8")
    png_dir = HERE / "png"
    png_dir.mkdir(exist_ok=True)
    pngs = [(s, render_png(edge, svgs[v], s, png_dir / f"{s}.png")) for s, v in SIZES.items()]
    ico = HERE / "wedget.ico"
    ico.write_bytes(pack_ico(pngs))
    raw = ico.read_bytes()  # 다시 읽어 확인: 항목 수와 크기
    got = [raw[6 + 16 * i] or 256 for i in range(struct.unpack("<H", raw[4:6])[0])]
    assert got == list(SIZES), got
    rc = find([r"C:\Program Files (x86)\Windows Kits\10\bin\10.*\x64\rc.exe"], "rc.exe(Windows SDK)")
    subprocess.run([rc, "/nologo", "/fo", str(HERE / "wedget.res"), str(HERE / "wedget.rc")], check=True, cwd=HERE)
    print(f"ok: {ico.name} {got}, wedget.res")


if __name__ == "__main__":
    main()
