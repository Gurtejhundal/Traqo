"""Encode PNG frame sequences into crisp palette-optimized animated GIFs using Pillow."""
from __future__ import annotations

from pathlib import Path
import sys
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]


def encode_gif(frames_dir: Path, out_gif: Path, duration_ms: list[int] | int, max_width: int | None = None, colors: int = 128, shared_palette: bool = False) -> None:
    files = sorted(frames_dir.glob("*.png"))
    if not files:
        raise SystemExit(f"No PNG frames found in {frames_dir}")
    rgb_frames: list[Image.Image] = []
    for f in files:
        im = Image.open(f).convert("RGB")
        if max_width and im.width > max_width:
            h = round(im.height * max_width / im.width)
            im = im.resize((max_width, h), Image.Resampling.LANCZOS)
        rgb_frames.append(im)
    if shared_palette:
        # Build one shared palette from the midpoint frame so delta frames compress heavily.
        pal = rgb_frames[len(rgb_frames) // 2].quantize(colors=colors, method=Image.Quantize.MEDIANCUT)
        imgs = [im.quantize(palette=pal, dither=Image.Dither.NONE) for im in rgb_frames]
        disposal = 1
    else:
        imgs = [im.quantize(colors=colors, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE) for im in rgb_frames]
        disposal = 2
    out_gif.parent.mkdir(parents=True, exist_ok=True)
    imgs[0].save(
        out_gif,
        save_all=True,
        append_images=imgs[1:],
        duration=duration_ms,
        loop=0,
        optimize=True,
        disposal=disposal,
    )
    print(f"Encoded {out_gif.relative_to(ROOT)}: {len(imgs)} frames, {out_gif.stat().st_size:,} bytes")


def main() -> int:
    mode = sys.argv[1] if len(sys.argv) > 1 else "demo"
    if mode == "demo":
        # 8 walkthrough frames: give key views comfortable reading time.
        frames_dir = ROOT / "test-results" / "showcase-frames"
        count = len(list(frames_dir.glob("*.png")))
        durations = [1100, 1400, 1600, 1200, 900, 1300, 1900, 1700][:count]
        while len(durations) < count:
            durations.append(1200)
        encode_gif(frames_dir, ROOT / "docs" / "screenshots" / "desktop-demo.gif", durations, max_width=1080)
    elif mode == "readme":
        tmp_base = Path(sys.argv[2])
        for name, fps in [("hero", 10), ("flow", 10), ("support", 10)]:
            encode_gif(tmp_base / name, ROOT / "docs" / "readme" / f"{name}.gif", round(1000 / fps), colors=48, shared_palette=True)
    elif mode == "pip-leap":
        frames_dir = ROOT / "test-results" / "pip-leap-frames"
        count = len(list(frames_dir.glob("*.png")))
        durations = [75] * count
        if count >= 1:
            durations[-1] = 1100
        encode_gif(frames_dir, ROOT / "docs" / "screenshots" / "pip-leap.gif", durations, max_width=720, colors=64, shared_palette=True)
    else:
        raise SystemExit(f"Unknown mode: {mode}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
