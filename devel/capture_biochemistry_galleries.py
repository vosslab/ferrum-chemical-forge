#!/usr/bin/env python3
"""Rebuild the beta sheet and fatty acid galleries using the local Ferrum CLI."""

# Standard Library
import argparse
import pathlib
import re
import tempfile

# Local modules
import beta_sheet_gallery
import fatty_acid_gallery
import gallery_artwork as art

SHEETS = art.DOCS / "BETA_SHEET_GALLERY.md"
ACIDS = art.DOCS / "FATTY_ACID_GALLERY.md"
SCREENSHOTS = art.DOCS / "screenshots"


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
def _plates(source: str, staging: pathlib.Path, prefix: str) -> list[pathlib.Path]:
	"""Require one accessible Markdown image per staged plate in its own gallery."""
	links = re.findall(r"!\[[^\]]+\]\(screenshots/([a-z0-9_]+\.webp)\)", source)
	plates = sorted(staging.glob(f"{prefix}_*.webp"))
	if not plates or sorted(links) != [plate.name for plate in plates]:
		raise ValueError(f"Check the {prefix} gallery image links against the generated plates")
	return plates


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
		plates = _plates(sheets, staging, "beta_sheet") + _plates(indexed, staging, "fatty_acids")
		if args.check:
			if indexed != acids:
				raise ValueError("Refresh the fatty acid index from the current structures")
			for path in plates:
				art.read_ink(SCREENSHOTS / path.name)
		else:
			SCREENSHOTS.mkdir(exist_ok=True)
			for path in plates:
				path.replace(SCREENSHOTS / path.name)
			if indexed != acids:
				ACIDS.write_text(indexed, encoding="utf-8")
	action = "Checked" if args.check else "Published"
	print(f"{action} {len(plates)} plates with {len(beta_sheet_gallery.SHEETS)} sheets and {len(rows)} acids")


if __name__ == "__main__":
	main()
