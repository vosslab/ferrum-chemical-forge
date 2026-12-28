#!/usr/bin/env python3
"""Pair Ferrum's cleavage and association loops for the reaction cookbook."""

# Standard Library
import pathlib
import tempfile
import subprocess

# PIP3 modules
import cv2
import numpy


ROOT = pathlib.Path(__file__).resolve().parents[1]
TARGET = ROOT / "docs/screenshots/reactions/reaction_bond_accents.webp"


#============================================
def render(name: str, work: pathlib.Path) -> dict[int, numpy.ndarray]:
	"""Read each displayed frame at its end time, including the final hold."""
	source = ROOT / "examples/reactions" / f"{name}.json"
	output = work / f"{name}.webp"
	subprocess.run([ROOT / "build/bin/ferrum", "reaction", "animate", source, "-o", output], check=True)
	ok, animation = cv2.imreadanimation(str(output))
	if not ok:
		raise ValueError(f"Cannot read {output}")
	frames = {}
	end = 0
	for frame, duration in zip(animation.frames, animation.durations, strict=True):
		end += int(duration)
		frames[end] = frame[:, :, :3]
	return frames


#============================================
def main() -> None:
	"""Keep both native timelines in sync even when one row holds a pose longer."""
	TARGET.parent.mkdir(parents=True, exist_ok=True)
	with tempfile.TemporaryDirectory(dir=TARGET.parent) as directory:
		work = pathlib.Path(directory)
		rows = [render(name, work) for name in ("hcl_cleavage", "association")]
		if max(rows[0]) != max(rows[1]):
			raise ValueError("Both demonstrations must have the same duration")
		# A shared camera keeps the labels and accents in place throughout both loops.
		ink = next(iter(rows[0].values())).copy()
		for row in rows:
			for frame in row.values():
				numpy.minimum(ink, frame, out=ink)
		x, y, width, height = cv2.boundingRect((ink.min(axis=2) < 245).astype(numpy.uint8))
		left, top = max(0, x - 36), max(0, y - 28)
		right = min(ink.shape[1], x + width + 36)
		bottom = min(ink.shape[0], y + height + 28)
		divider = numpy.full((1, right - left, 3), (222, 218, 210), dtype=numpy.uint8)
		command = ["img2webp", "-loop", "0", "-lossy", "-q", "90"]
		start = 0
		for end in sorted(rows[0].keys() | rows[1].keys()):
			first, second = (next(frame for t, frame in row.items() if t >= end) for row in rows)
			pair = numpy.vstack((first[top:bottom, left:right], divider, second[top:bottom, left:right]))
			path = work / f"{start}.png"
			if not cv2.imwrite(str(path), pair):
				raise ValueError(f"Cannot write {path}")
			command.extend(["-d", str(end - start), str(path)])
			start = end
		output = work / TARGET.name
		subprocess.run([*command, "-o", str(output)], check=True)
		output.replace(TARGET)


if __name__ == "__main__":
	main()
