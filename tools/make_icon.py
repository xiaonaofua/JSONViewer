"""生成 JSON 预览器图标：与 MD 预览器同款的黑色圆角底，白色花括号 { }。

用法：python tools/make_icon.py（需要 Pillow），输出 app/jsonview.ico
"""
from pathlib import Path

from PIL import Image, ImageDraw

SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
SS = 8  # 超采样倍数
W, H = 208, 128


def draw(size):
    s = size * SS
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    margin = 0 if size <= 24 else s * 0.03
    k = (s - 2 * margin) / W
    oy = (s - H * k) / 2
    pt = lambda x, y: (margin + x * k, oy + y * k)
    d.rounded_rectangle([pt(0, 0), pt(W, H)], radius=15 * k, fill=(0, 0, 0, 255),
                        outline=(255, 255, 255, 90), width=max(1, round(s / 128)))
    # 左花括号的折线，右边镜像
    left = [(84, 28), (64, 28), (64, 58), (48, 64), (64, 70), (64, 100), (84, 100)]
    for pts in (left, [(W - x, y) for x, y in left]):
        d.line([pt(*p) for p in pts], fill="white", width=round(16 * k), joint="curve")
    r = 9
    for y in (50, 78):
        d.ellipse([pt(W / 2 - r, y - r), pt(W / 2 + r, y + r)], fill="white")
    return img.resize((size, size), Image.LANCZOS)


images = [draw(n) for n in SIZES]
out = Path(__file__).resolve().parent.parent / "app" / "jsonview.ico"
images[-1].save(out, format="ICO", sizes=[(n, n) for n in SIZES], append_images=images[:-1])
print("已生成", out)
