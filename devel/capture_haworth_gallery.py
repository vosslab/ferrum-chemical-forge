#!/usr/bin/env python3
"""Render, measure and publish the Ferrum Haworth gallery."""

# Standard Library
import argparse
import concurrent.futures
import itertools
import json
import pathlib
import subprocess
import sys
import tempfile

# Third-party modules
import cv2
import lxml.etree
import numpy
import resvg_py

# Local modules
import gallery_ink
import haworth_series as series

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests/e2e"))

import e2e_measure_haworth as audit
import e2e_stereo_depiction as stereo

CLI = ROOT / "build/bin/ferrum"
DOCS = ROOT / "docs"
GALLERY = DOCS / "galleries/HAWORTH_GALLERY.md"
SCREENSHOTS = DOCS / "screenshots/haworth"
FONT = ROOT / "packages/ferrum-rust/crates/render/assets/fonts/atkinson_hyperlegible_next/ttf"
BEGIN = "<!-- screenshots:begin (managed by screenshot-docs) -->"
END = "<!-- screenshots:end -->"


#============================================
def parse_args() -> argparse.Namespace:
	"""Select publication or a temporary CDML-only verification run."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument(
		"--check-cdml", action="store_true",
		help="verify all projections without publishing gallery artifacts",
	)
	parser.add_argument(
		"--ferrum", type=pathlib.Path, default=CLI, help="Ferrum executable to verify",
	)
	return parser.parse_args()


#============================================
def render_case(
	case: series.GalleryCase, cdml: bool, destination: pathlib.Path,
	ferrum: pathlib.Path,
) -> None:
	"""Ask the native code-to-Haworth command for one publication artifact."""
	command = [
		str(ferrum), "haworth", "--sugar-code", case.code, "--ring", case.form,
		"--anomer", case.anomer, "-o", str(destination),
	]
	if cdml:
		command.insert(-2, "--cdml")
	result = subprocess.run(command, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
	if result.returncode != 0 or result.stdout or result.stderr or not destination.is_file():
		raise ValueError(f"native Haworth command did not publish {destination.name}: {result.stderr.strip()}")


#============================================
def capture(case: series.GalleryCase, staging: pathlib.Path, ferrum: pathlib.Path) -> dict:
	"""Require both the configured faces and the rendered ink before publication."""
	svg = staging / f"{case.slug}.svg"
	document = staging / f"{case.slug}.cdml"
	ratios = check_cdml(case, staging, ferrum)
	render_case(case, False, svg, ferrum)
	result = audit.inspect_ink(svg, document)
	result.update(ratios)
	result["image"] = f"{SCREENSHOTS.relative_to(ROOT)}/haworth_{case.plate_slug}.webp"
	result.update(code=case.code, form=case.form, anomer=case.anomer)
	return result


#============================================
def check_cdml(case: series.GalleryCase, staging: pathlib.Path, ferrum: pathlib.Path) -> dict[str, float]:
	"""Verify one CDML projection and report its side-bond proportions."""
	document = staging / f"{case.slug}.cdml"
	render_case(case, True, document, ferrum)
	projection = series.check_projection(case, document)
	try:
		return gallery_ink.verify_bond_to_label_ratios(projection)
	except ValueError as error:
		raise ValueError(f"{case.title}: {error}") from error


#============================================
def check_cdml_cases(cases: list[series.GalleryCase], ferrum: pathlib.Path) -> None:
	"""Run the complete structural contract in temporary storage only."""
	with tempfile.TemporaryDirectory() as temporary:
		staging = pathlib.Path(temporary).resolve()
		with concurrent.futures.ThreadPoolExecutor(max_workers=4) as executor:
			list(executor.map(check_cdml, cases, itertools.repeat(staging), itertools.repeat(ferrum)))


#============================================
def panel(
	case: series.GalleryCase, staging: pathlib.Path,
) -> tuple[str, tuple[float, ...]]:
	"""Register each CLI drawing on the midpoint of its heavy foreground edge."""
	svg = stereo.xml((staging / f"{case.slug}.svg").read_text(), case.slug)
	document = stereo.xml((staging / f"{case.slug}.cdml").read_text(), case.slug)
	front = document.find(".//{*}bond[@type='q1']")
	vertices = [
		document.find(f".//{{*}}atom[@id='{front.attrib[end]}']/{{*}}point")
		for end in ("start", "end")
	]
	x, y = (
		sum(stereo.coordinate_points(vertex.attrib[axis]) for vertex in vertices) / 2
		for axis in ("x", "y")
	)
	left, top, width, height = map(float, svg.attrib["viewBox"].split())
	bounds = (left - x, top - y, left + width - x, top + height - y)
	ink = lxml.etree.tostring(svg[0], encoding="unicode")
	group = f'<g transform="translate({-x} {-y})">{ink}</g>'
	return group, bounds


#============================================
def plate(
	cases: list[series.GalleryCase], staging: pathlib.Path,
	destination: pathlib.Path,
) -> None:
	"""Compose four unmodified vector drawings on a shared scale and white background."""
	panels = [panel(case, staging) for case in cases]
	left, top, right, bottom = zip(*(bounds for _, bounds in panels))
	width = max(right) - min(left)
	height = max(bottom) - min(top)
	scale = min(720 / width, 630 / height)
	x = 400 - scale * (min(left) + max(right)) / 2
	y = 441 - scale * (min(top) + max(bottom)) / 2
	parts = [
		'<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1600">',
		'<rect width="1600" height="1600" fill="white"/>',
		'<path d="M800 40 V1560 M40 800 H1560" stroke="#cedbe3" stroke-width="3"/>',
	]
	for index, (case, (group, _)) in enumerate(zip(cases, panels, strict=True)):
		row, column = divmod(index, 2)
		color = ("#00675f", "#54458a")[row]
		# The bundled Atkinson face keeps the concise heptose captions readable.
		caption = case.compact_title
		parts.extend([
			f'<g transform="translate({800 * column} {800 * row})">',
			f'<text x="400" y="80" text-anchor="middle" fill="{color}" font-size="53" '
			f'font-family="Atkinson Hyperlegible Next" font-weight="700">{caption}</text>',
			f'<g transform="translate({x} {y}) scale({scale})">{group}</g></g>',
		])
	parts.append("</svg>")
	png = resvg_py.svg_to_bytes(
		svg_string="".join(parts), skip_system_fonts=True,
		font_files=[str(FONT / "atkinson_hyperlegible_next_bold.ttf")],
	)
	subprocess.run(["cwebp", "-quiet", "-q", "90", "-o", str(destination), "--", "-"], input=png, check=True)
	check_plate(destination)


#============================================
def check_plate(webp: pathlib.Path) -> None:
	"""Catch blank captions and clipped panels in the decoded final WebP."""
	image = cv2.imread(str(webp), cv2.IMREAD_GRAYSCALE)
	for y in (0, 800):
		for x in (0, 800):
			panel = image[y:y + 800, x:x + 800] < 160
			if not panel[:105].any() or not panel[105:].any():
				raise ValueError("Missing gallery caption or drawing")
			# Include the white gutter between the caption and the structure.
			if numpy.any(panel[:, [0, -1]]) or numpy.any(panel[[0, 105, -1]]):
				raise ValueError("A gallery panel crosses its frame")


#============================================
def paired_cases(cases: list[series.GalleryCase]) -> dict[tuple[str, str], list[series.GalleryCase]]:
	"""Arrange each code and its mirror as alpha/beta rows on one plate."""
	groups = {}
	for case in cases:
		groups.setdefault(case.plate_key, {})[case.code, case.anomer] = case
	plates = {}
	for key, members in groups.items():
		code, _form = key
		mirror = members[code, "alpha"].mirror_code
		ordered = [members[source, anomer] for source in (code, mirror) for anomer in ("alpha", "beta")]
		plates[key] = ordered
	return plates


#============================================
def gallery_text(cases: list[series.GalleryCase], staging: pathlib.Path) -> str:
	"""Build a linked index and a comparison plate for every eligible ring."""
	groups = paired_cases(cases)
	index = []
	body = []
	for form in ("pyranose", "furanose"):
		plates = [ordered for (_, plate_form), ordered in groups.items() if plate_form == form]
		plates.sort(key=lambda ordered: ordered[0].ring_title.lower())
		index.append(f"**{form.capitalize()}s**")
		index.append("")
		index.append(" &middot;\n".join(
			f"[{ordered[0].ring_title}](#{ordered[0].ring_title.lower()})"
			for ordered in plates
		))
		index.append("")
		body.extend([f"## {form.capitalize()}s", ""])
		for ordered in plates:
			ring = ordered[0].ring_title
			filename = f"haworth_{ordered[0].plate_slug}.webp"
			plate(ordered, staging, staging / filename)
			alt = f"{ring} with alpha left and beta right. "
			alt += f"{ordered[0].name} above and {ordered[2].name} below."
			body.extend([
				f"### {ring}", "",
				f"![{alt}](../{SCREENSHOTS.relative_to(DOCS)}/{filename})", "",
				f"{ordered[0].name} `{ordered[0].code}` &middot; "
				f"{ordered[2].name} `{ordered[2].code}`",
			])
			body.extend(["", "[Back to the index](#find-a-sugar)", ""])
	source = GALLERY.read_text(encoding="utf-8")
	if source.count(BEGIN) != 1 or source.count(END) != 1:
		raise ValueError("Haworth gallery needs one managed screenshot block")
	before, rest = source.split(BEGIN)
	_, after = rest.split(END)
	content = "\n".join([BEGIN, "", *index, *body, END])
	return before + content + after


#============================================
def main() -> None:
	"""Stage all drawings before updating the durable gallery and measurement report."""
	args = parse_args()
	cases = series.gallery_cases()
	if args.check_cdml:
		check_cdml_cases(cases, args.ferrum)
		print(f"Verified {len(cases)} Haworth CDML projections")
		return
	output = ROOT / "output/haworth"
	output.mkdir(parents=True, exist_ok=True)
	receipt = output / "gallery_measurements.json"
	receipt.unlink(missing_ok=True)
	with tempfile.TemporaryDirectory(dir=output) as temporary:
		staging = pathlib.Path(temporary).resolve()
		with concurrent.futures.ThreadPoolExecutor(max_workers=4) as executor:
			results = list(executor.map(capture, cases, itertools.repeat(staging), itertools.repeat(args.ferrum)))
		failures = [case.title for case, row in zip(cases, results, strict=True) if row["violations"]]
		if failures:
			raise ValueError(f"Haworth ink violations in {failures}")
		text = gallery_text(cases, staging)
		report = json.dumps({"drawings": results}, indent=2, allow_nan=False)
		SCREENSHOTS.mkdir(parents=True, exist_ok=True)
		for path in staging.glob("haworth_*.webp"):
			path.replace(SCREENSHOTS / path.name)
		GALLERY.write_text(text, encoding="utf-8")
		receipt.write_text(report + "\n", encoding="utf-8")
	print(f"Published {len(cases)} measured drawings in {GALLERY.name}")


if __name__ == "__main__":
	main()
