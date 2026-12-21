# Turns the VIking logo (a transparent PNG/WebP) into the launcher art.
# Usage: python -I scripts/viking-logo.py <logo> launcher/public/brand launcher/src-tauri/icons
import sys
from PIL import Image
src, brand, icons = sys.argv[1:4]
im = Image.open(src).convert('RGBA')
r, g, b, a = im.split()
a = a.point(lambda v: 0 if v < 24 else (255 if v > 200 else v))
im = Image.merge('RGBA', (r, g, b, a))
# Wordmark gap: first fully empty row band below the helmet.
rows = [any(a.getpixel((x, y)) for x in range(0, 1024, 2)) for y in range(1024)]
gap = next(y for y in range(650, 760) if not rows[y])
def square(img, pad):
    bb = img.getchannel('A').getbbox(); img = img.crop(bb)
    s = int(max(img.size) * (1 + 2 * pad)); out = Image.new('RGBA', (s, s), (0, 0, 0, 0))
    out.paste(img, ((s - img.width) // 2, (s - img.height) // 2), img); return out
full = square(im, 0.04)
helmet = square(im.crop((0, 0, 1024, gap)), 0.04)
full.resize((512, 512), Image.LANCZOS).save(f'{brand}/viking-logo.png', optimize=True)
helmet.resize((256, 256), Image.LANCZOS).save(f'{brand}/viking-helmet.png', optimize=True)
helmet.resize((64, 64), Image.LANCZOS).save(f'{brand}/viking-favicon.png', optimize=True)
# Window/exe icon: helmet on a dark rounded tile so it reads on any taskbar.
from PIL import ImageDraw
T = 512; tile = Image.new('RGBA', (T, T), (0, 0, 0, 0))
ImageDraw.Draw(tile).rounded_rectangle((0, 0, T - 1, T - 1), radius=96, fill=(11, 15, 20, 255))
h = helmet.resize((440, 440), Image.LANCZOS); tile.paste(h, (36, 36), h)
tile.save(f'{icons}/icon.png', optimize=True)
tile.save(f'{icons}/icon.ico', sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
print('gap', gap, 'full', full.size, 'helmet', helmet.size)
