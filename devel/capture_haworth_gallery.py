#!/usr/bin/env python3
"""Render, measure and publish the Ferrum Haworth gallery."""

# Standard Library
import concurrent.futures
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
import haworth_series as series

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests/e2e"))

import e2e_measure_haworth as audit
import e2e_stereo_depiction as stereo

CLI = ROOT / "build/bin/ferrum"
DOCS = ROOT / "docs"
GALLERY = DOCS / "HAWORTH_GALLERY.md"
FONT = ROOT / "packages/ferrum-rust/crates/render/assets/fonts/atkinson_hyperlegible_next/ttf"
BEGIN = "<!-- screenshots:begin (managed by screenshot-docs) -->"
END = "<!-- screenshots:end -->"


#============================================
def render_case(
	case: series.GalleryCase, cdml: bool, destination: pathlib.Path,
) -> None:
	"""Ask the native code-to-Haworth command for one publication artifact."""
	command = [
		str(CLI), "haworth", "--sugar-code", case.code, "--ring", case.form,
		"--anomer", case.anomer, "-o", str(destination),
	]
	if cdml:
		command.insert(-2, "--cdml")
	result = subprocess.run(command, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
	if result.returncode != 0 or result.stdout or result.stderr or not destination.is_file():
		raise ValueError(f"native Haworth command did not publish {destination.name}: {result.stderr.strip()}")


#============================================
def capture(
	case: series.GalleryCase, drawings: pathlib.Path, documents: pathlib.Path,
) -> dict:
	"""Require both the configured faces and the rendered ink before publication."""
	svg = drawings / f"{case.slug}.svg"
	document = documents / f"{case.slug}.cdml"
	render_case(case, True, document)
	series.check_projection(case, document)
	render_case(case, False, svg)
	result = audit.inspect_ink(svg, document)
	ring = case.title.split("-", 2)[2]
	result["image"] = f"docs/screenshots/haworth_{ring}.webp"
	result.update(code=case.code, form=case.form, anomer=case.anomer)
	return result


#============================================
def panel(
	case: series.GalleryCase, drawings: pathlib.Path, documents: pathlib.Path,
) -> tuple[str, tuple[float, ...]]:
	"""Register each CLI drawing on the midpoint of its heavy foreground edge."""
	svg = stereo.xml((drawings / f"{case.slug}.svg").read_text(), case.slug)
	document = stereo.xml((documents / f"{case.slug}.cdml").read_text(), case.slug)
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
	cases: list[series.GalleryCase], drawings: pathlib.Path, documents: pathlib.Path,
	destination: pathlib.Path,
) -> None:
	"""Compose four unmodified vector drawings on a shared scale and white background."""
	panels = [panel(case, drawings, documents) for case in cases]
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
		# The bundled Atkinson face covers the spelled-out anomer names.
		caption = case.title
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
def description(case: series.GalleryCase) -> str:
	"""Expose the stereochemical difference between plates in the image description."""
	first = 3 if case.code.startswith("MK") else 2
	last = first + series.RING_CARBONS[case.form] - 3
	faces = ["up" if marker == "L" else "down" for marker in case.code[first - 1:last]]
	return f"{case.name} hydroxyls from C{first} to C{last} point {', '.join(faces)}"


#============================================
def gallery_text(cases: list[series.GalleryCase], staging: pathlib.Path) -> str:
	"""Build a linked index and a comparison plate for every eligible ring."""
	groups = {}
	for case in cases:
		ring = case.title.split("-", 2)[2]
		groups.setdefault(ring, {})[case.name[0], case.anomer] = case
	index = []
	body = []
	for form in ("pyranose", "furanose"):
		rings = sorted(ring for ring in groups if ring.endswith(form))
		index.append(f"**{form.capitalize()}s**")
		index.append("")
		index.append(" &middot;\n".join(f"[{ring.capitalize()}](#{ring})" for ring in rings))
		index.append("")
		body.extend([f"## {form.capitalize()}s", ""])
		for ring in rings:
			ordered = [groups[ring][side, anomer] for side in "DL" for anomer in ("alpha", "beta")]
			filename = f"haworth_{ring}.webp"
			plate(
				ordered, staging / "haworth", staging / "cdml",
				staging / "screenshots" / filename,
			)
			alt = f"{ring.capitalize()} with alpha left, beta right, D above and L below. "
			alt += description(ordered[0]) + ". The L series reverses these positions."
			body.extend([
				f"### {ring.capitalize()}", "",
				f"![{alt}](screenshots/{filename})", "",
				f"{ordered[0].name} `{ordered[0].code}` &middot; {ordered[2].name} `{ordered[2].code}`",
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
	cases = series.gallery_cases()
	output = ROOT / "output/haworth"
	output.mkdir(parents=True, exist_ok=True)
	receipt = output / "gallery_measurements.json"
	receipt.unlink(missing_ok=True)
	with tempfile.TemporaryDirectory(dir=output) as temporary:
		staging = pathlib.Path(temporary)
		drawings = staging / "haworth"
		drawings.mkdir()
		# CDML is evidence for this run only. The sugar-code command recreates it.
		documents = staging / "cdml"
		documents.mkdir()
		(staging / "screenshots").mkdir()
		with concurrent.futures.ThreadPoolExecutor(max_workers=4) as executor:
			results = list(executor.map(capture, cases, [drawings] * len(cases), [documents] * len(cases)))
		failures = [case.title for case, row in zip(cases, results, strict=True) if row["violations"]]
		if failures:
			raise ValueError(f"Haworth ink violations in {failures}")
		text = gallery_text(cases, staging)
		report = json.dumps({"drawings": results}, indent=2, allow_nan=False)
		(DOCS / "screenshots").mkdir(exist_ok=True)
		for path in (staging / "screenshots").glob("haworth_*.webp"):
			path.chmod(0o644)
			path.replace(DOCS / "screenshots" / path.name)
		GALLERY.write_text(text, encoding="utf-8")
		receipt.write_text(report + "\n", encoding="utf-8")
	print(f"Published {len(cases)} measured drawings in {GALLERY.name}")


if __name__ == "__main__":
	main()
