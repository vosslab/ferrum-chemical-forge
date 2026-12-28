#!/usr/bin/env python3
"""Rebuild the beta sheet and fatty acid galleries using the local Ferrum CLI."""

# Standard Library
import argparse
import pathlib
import tempfile

# Local modules
import beta_sheet_gallery
import fatty_acid_gallery
import gallery_artwork as art

SHEETS = art.DOCS / "galleries/BETA_SHEET_GALLERY.md"
ACIDS = art.DOCS / "galleries/FATTY_ACID_GALLERY.md"


#============================================
def _catalog(source: str, rows: list[str]) -> str:
	"""Keep one accessible index in sync with the drawings and their molecular identities."""
	begin = "<!-- acids:begin -->"
	end = "<!-- acids:end -->"
	before, table = source.split(begin)
	_, after = table.split(end)
	header = "| Fatty acid | Carbons and double bonds | Configuration and positions | Family |"
	index = "\n".join([begin, "", header, "| --- | --- | --- | --- |", *rows, "", end])
	updated = before + index + after
	return updated


#============================================
def main() -> None:
	"""Check all rendered scenes and captions before publishing either gallery."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--check", action="store_true", help="render and verify without publishing")
	args = parser.parse_args()
	records = art.pubchem_records()
	sheets = SHEETS.read_text(encoding="utf-8")
	acids = ACIDS.read_text(encoding="utf-8")
	output = art.ROOT / "output"
	output.mkdir(exist_ok=True)
	with tempfile.TemporaryDirectory(dir=output) as temporary:
		staging = pathlib.Path(temporary)
		beta_sheet_gallery.capture(records, staging)
		rows = fatty_acid_gallery.capture(records, staging)
		indexed = _catalog(acids, rows)
		plates = art.gallery_plates(sheets, staging, "beta_sheet", "beta_sheets")
		plates.update(art.gallery_plates(indexed, staging, "fatty_acids", "fatty_acids"))
		if args.check:
			if indexed != acids:
				raise ValueError("Refresh the fatty acid index from the current structures")
			for destination in plates.values():
				art.read_ink(destination)
		else:
			for path, destination in plates.items():
				destination.parent.mkdir(parents=True, exist_ok=True)
				path.replace(destination)
			if indexed != acids:
				ACIDS.write_text(indexed, encoding="utf-8")
	action = "Checked" if args.check else "Published"
	print(f"{action} {len(plates)} plates with {len(beta_sheet_gallery.SHEETS)} sheets and {len(rows)} acids")


if __name__ == "__main__":
	main()
