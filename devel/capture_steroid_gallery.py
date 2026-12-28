#!/usr/bin/env python3
"""Rebuild the steroid gallery from Ferrum-rendered PubChem structures."""

# Standard Library
import argparse
import pathlib
import re
import tempfile

# Local modules
import gallery_artwork as art
import steroid_gallery


GALLERY = art.DOCS / "STEROID_GALLERY.md"
SCREENSHOTS = art.DOCS / "screenshots"


#============================================
def _catalog(source: str, rows: list[str]) -> str:
	"""Replace only the generated source index."""
	begin = "<!-- steroids:index:begin -->"
	end = "<!-- steroids:index:end -->"
	before, content = source.split(begin)
	_, after = content.split(end)
	return "\n".join((
		before.rstrip(), "", begin, "",
		"| Structure | Formula | Comparison cue |",
		"| --- | --- | --- |", *rows, "", end, "", after.lstrip(),
	))


#============================================
def _plates(source: str, staging: pathlib.Path) -> list[pathlib.Path]:
	"""Require the page and its generated screenshot set to agree exactly."""
	links = re.findall(r"!\[[^]]+\]\(screenshots/([a-z0-9_]+\.webp)\)", source)
	plates = sorted(staging.glob("steroids_*.webp"))
	if not plates or sorted(links) != [path.name for path in plates]:
		raise ValueError("Steroid gallery image links do not match generated plates")
	return plates


#============================================
def main() -> None:
	"""Render, verify, and publish the managed gallery images and source table."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--check", action="store_true", help="verify committed gallery artifacts")
	args = parser.parse_args()
	source = GALLERY.read_text(encoding="utf-8")
	(art.ROOT / "output").mkdir(exist_ok=True)
	with tempfile.TemporaryDirectory(dir=art.ROOT / "output") as temporary:
		staging = pathlib.Path(temporary)
		rows = steroid_gallery.capture(art.pubchem_records(), staging)
		updated = _catalog(source, rows)
		plates = _plates(updated, staging)
		if args.check:
			if updated != source:
				raise ValueError("Refresh the steroid source table from current records")
			for plate in plates:
				art.read_ink(SCREENSHOTS / plate.name)
		else:
			SCREENSHOTS.mkdir(exist_ok=True)
			for plate in plates:
				plate.replace(SCREENSHOTS / plate.name)
			GALLERY.write_text(updated, encoding="utf-8")
	print(f"{'Checked' if args.check else 'Published'} {len(plates)} steroid plates with {len(rows)} structures")


if __name__ == "__main__":
	main()
