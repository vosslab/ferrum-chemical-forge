#!/usr/bin/env python3
"""Rebuild the steroid gallery from Ferrum-rendered PubChem structures."""

# Standard Library
import argparse
import pathlib
import tempfile

# Local modules
import gallery_artwork as art
import steroid_gallery


GALLERY = art.DOCS / "galleries/STEROID_GALLERY.md"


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
		plates = art.gallery_plates(updated, staging, "steroids", "steroids")
		if args.check:
			if updated != source:
				raise ValueError("Refresh the steroid source table from current records")
			for destination in plates.values():
				art.read_ink(destination)
		else:
			for path, destination in plates.items():
				destination.parent.mkdir(parents=True, exist_ok=True)
				path.replace(destination)
			GALLERY.write_text(updated, encoding="utf-8")
	print(f"{'Checked' if args.check else 'Published'} {len(plates)} steroid plates with {len(rows)} structures")


if __name__ == "__main__":
	main()
