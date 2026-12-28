"""Render documentation structures with Ferrum and typeset comparison plates."""

# Standard Library
import re
import html
import pathlib
import subprocess

# Third-party modules
import cv2
import lxml.etree
import numpy
import resvg_py
import yaml

# Local modules
import gallery_ink

ROOT = pathlib.Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"
FONT = ROOT / "packages/ferrum-rust/crates/render/assets/fonts/atkinson_hyperlegible_next/ttf"
CLI = ROOT / "build/bin/ferrum"
CDML = "{urn:ferrum:cdml}"
INK = "#172e42"
TEAL = "#00675f"
PURPLE = "#59459d"
DETAIL_CENTERS = (420, 1260)
DETAIL_WIDTH = 756


#============================================
def gallery_plates(
		source: str, staging: pathlib.Path, prefix: str, folder: str,
		) -> dict[pathlib.Path, pathlib.Path]:
	"""Match the complete set of gallery links to staged plates and their destinations."""
	links = re.findall(r"!\[[^]]+\]\(([^)]+\.webp)\)", source)
	plates = sorted(staging.glob(f"{prefix}_*.webp"))
	directory = DOCS / "screenshots" / folder
	if not plates or sorted(links) != [f"../screenshots/{folder}/{path.name}" for path in plates]:
		raise ValueError(f"Check the {folder} gallery links against the generated plates")
	return {path: directory / path.name for path in plates}


#============================================
def pubchem_records() -> dict[int, dict]:
	"""Load the same offline SMILES sources used by the documentation tour."""
	path = ROOT / "data/pubchem_molecules_data.yml"
	data = yaml.safe_load(path.read_text(encoding="utf-8"))
	return data["cid_to_data"]


#============================================
def convert(source: bytes, input_format: str, output_format: str) -> bytes:
	"""Exercise Ferrum's interchange boundary in memory."""
	command = [str(CLI), "convert", "-", "--from", input_format, "--to", output_format, "-o", "-"]
	result = subprocess.run(command, input=source, stdout=subprocess.PIPE, check=True)
	return result.stdout


#============================================
def molecule(record: dict) -> lxml.etree._Element:
	"""Start each arrangement from a native SMILES import."""
	cdml = convert(record["SMILES"].encode("ascii"), "smiles", "cdml")
	return lxml.etree.fromstring(cdml)


#============================================
def render(document: lxml.etree._Element) -> lxml.etree._Element:
	"""Render every chemical stroke, glyph and contact through the CLI."""
	command = [str(CLI), "render", "-", "--skeletal", "--to", "svg", "-o", "-"]
	result = subprocess.run(
		command, input=lxml.etree.tostring(document), stdout=subprocess.PIPE, check=True,
	)
	svg = lxml.etree.fromstring(result.stdout)
	gallery_ink.verify(document, svg)
	return svg


#============================================
def label(x: float, y: float, text: str, label_size: int, color: str = INK, anchor: str = "start") -> str:
	"""Typeset captions only. Atom labels are always the CLI's vector outlines."""
	element = (
		f'<text x="{x}" y="{y}" font-size="{label_size}" fill="{color}" text-anchor="{anchor}" '
		f'font-family="Atkinson Hyperlegible Next" font-weight="700">{html.escape(text)}</text>'
	)
	return element


#============================================
def place(svg: lxml.etree._Element, x: float, y: float, pixels_per_point: float) -> str:
	"""Move the complete Ferrum scene as one unit with a uniform magnification."""
	ink = "".join(lxml.etree.tostring(group, encoding="unicode") for group in svg)
	group = f'<g transform="translate({x} {y}) scale({pixels_per_point})">{ink}</g>'
	return group


#============================================
def detail(center: int, y: int, height: int, view_box: str, drawing: str) -> str:
	"""Frame one of two magnified details without redrawing any of the chemical ink."""
	x = center - DETAIL_WIDTH // 2
	frame = (
		f'<rect x="{x}" y="{y}" width="{DETAIL_WIDTH}" height="{height}" fill="#f3f7fa"/>'
		f'<svg x="{x}" y="{y}" width="{DETAIL_WIDTH}" height="{height}" viewBox="{view_box}" overflow="hidden">'
		f'{drawing}</svg>'
	)
	return frame


#============================================
def webp(path: pathlib.Path, width: int, height: int, parts: list[str]) -> numpy.ndarray:
	"""Encode once and inspect the decoded file before the gallery can publish."""
	body = "".join(parts)
	svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">{body}</svg>'
	png = resvg_py.svg_to_bytes(
		svg_string=svg, background="white", skip_system_fonts=True,
		font_files=[str(FONT / "atkinson_hyperlegible_next_bold.ttf")],
	)
	subprocess.run(["cwebp", "-quiet", "-q", "90", "-o", str(path), "--", "-"], input=png, check=True)
	ink = read_ink(path)
	if ink.shape != (height, width):
		raise ValueError(f"{path.name} cannot be decoded at the intended size")
	return ink


#============================================
def read_ink(path: pathlib.Path) -> numpy.ndarray:
	"""Check that the encoded plate opens and its dark strokes fit inside the frame."""
	image = cv2.imread(str(path), cv2.IMREAD_GRAYSCALE)
	if image is None:
		raise ValueError(f"Cannot decode {path}")
	ink = image < 165
	if not ink.any() or ink[[0, -1], :].any() or ink[:, [0, -1]].any():
		raise ValueError(f"{path.name} has missing or clipped ink")
	return ink
