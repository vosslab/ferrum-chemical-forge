#!/usr/bin/env python3
"""Animate an authored CDML molecule through Ferrum's CLI using Python's standard library."""

# Standard Library
import json
import argparse
import pathlib
import shutil
import subprocess

CARBON = "methanol/c1"
OXYGEN = "methanol/o1"
SVG_NAMESPACE = b'xmlns="http://www.w3.org/2000/svg"'


def parse_args() -> argparse.Namespace:
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument(
		"-f", "--ferrum", dest="ferrum", type=pathlib.Path, required=True,
		help="Path to the ferrum executable",
	)
	parser.add_argument(
		"-o", "--output-dir", dest="output_dir", type=pathlib.Path, required=True,
		help="Directory for the example input and rendered artifacts",
	)
	return parser.parse_args()


def methanol_reaction(highlight_atom: str) -> bytes:
	document = {
		"schema": "ferrum-reaction-v2",
		"initial": {"cdml_file": "methanol_initial.cdml"},
		"canvas": {"width": 200, "height": 120, "background": "#ffffff"},
		"timing": {"fps": 25, "end_hold_ms": 200},
		"steps": [{
			"duration_ms": 400,
			"to": {"cdml_file": "methanol_product.cdml"},
			"animation": {"style": "smooth"},
			"highlights": [{"kind": "atom", "atom": highlight_atom, "color": "#00aaff"}],
		}],
	}
	text = json.dumps(document, indent=2) + "\n"
	return text.encode("utf-8")


def run_reaction(
	ferrum: pathlib.Path, *arguments: str, payload: bytes | None = None, check: bool = True,
) -> subprocess.CompletedProcess[bytes]:
	# Use an argument list and keep stderr apart from JSON or binary stdout.
	result = subprocess.run([ferrum, "reaction", *arguments], input=payload, capture_output=True)
	if check and result.returncode != 0:
		diagnostic = result.stderr.decode("utf-8", errors="replace").strip()
		raise RuntimeError(f"ferrum reaction {arguments[0]} failed: {diagnostic}")
	return result


def check_pose(frame: dict, carbon: tuple[float, float], oxygen: tuple[float, float]) -> None:
	if frame["label_size"] != 20.0:
		raise ValueError("Expected a fixed 20 pt label size from the 40 pt bond")
	positions = {
		atom["id"]: (atom["position"]["x"], atom["position"]["y"])
		for atom in frame["atoms"]
	}
	if positions != {CARBON: carbon, OXYGEN: oxygen}:
		raise ValueError(f"Unexpected methanol pose: {positions}")
	if frame["bonds"] != [{"bond": {"a": CARBON, "b": OXYGEN}, "order": 1}]:
		raise ValueError("Expected a single carbon-oxygen bond")


def check_inspection(inspection: dict) -> None:
	if inspection["schema"] != "ferrum-reaction-v2" or inspection["duration_ms"] != 600:
		raise ValueError("Expected a 600 ms version-two reaction")
	(step,) = inspection["steps"]
	if (step["start_ms"], step["end_ms"]) != (0, 400):
		raise ValueError("Expected interpolation from 0 to 400 ms")
	if step["highlights"] != [{"kind": "atom", "atom": OXYGEN, "color": "#00aaff"}]:
		raise ValueError("Expected an oxygen highlight during interpolation")
	check_pose(inspection["initial"], (45, 70), (85, 70))
	check_pose(step["state"], (105, 50), (145, 50))


def check_invalid_reference(ferrum: pathlib.Path, input_path: pathlib.Path) -> None:
	bad_atom = "methanol/missing"
	input_path.write_bytes(methanol_reaction(bad_atom))
	result = run_reaction(
		ferrum, "validate", str(input_path), "--json", check=False,
	)
	diagnostic = result.stderr.decode("utf-8", errors="replace").strip()
	if result.returncode == 0 or result.stdout:
		raise ValueError("Ferrum should reject an unknown atom with a nonzero exit and empty stdout")
	if "step 1" not in diagnostic or bad_atom not in diagnostic:
		raise ValueError(f"Expected an unknown-atom error in step 1, got {diagnostic!r}")
	print(f"Expected validation error: {diagnostic}")


def copy_sources(output_dir: pathlib.Path) -> None:
	source_dir = pathlib.Path(__file__).with_name("consumer")
	for filename in ("methanol_initial.cdml", "methanol_product.cdml"):
		shutil.copyfile(source_dir / filename, output_dir / filename)


def write_artifacts(ferrum: pathlib.Path, input_path: pathlib.Path) -> None:
	render = ("render", str(input_path), "--to", "svg")
	first_svg = run_reaction(ferrum, *render, "--at-ms", "0").stdout
	endpoint_svg = run_reaction(ferrum, *render, "--at-ms", "400").stdout
	webp = run_reaction(ferrum, "animate", str(input_path), "--to", "webp").stdout

	for svg in (first_svg, endpoint_svg):
		root = svg.split(b">", maxsplit=1)[0]
		if not root.startswith(b"<svg ") or SVG_NAMESPACE not in root:
			raise ValueError("Expected an SVG image")
	if first_svg == endpoint_svg:
		raise ValueError("Expected motion to produce different SVG frames")
	if webp[:4] != b"RIFF" or webp[8:12] != b"WEBP":
		raise ValueError("Expected a WebP image")
	# The animation flag lives in the first byte of the extended WebP header.
	if webp[12:16] != b"VP8X" or len(webp) <= 20 or not webp[20] & 0x02:
		raise ValueError("Expected a WebP animation")

	(input_path.parent / "first.svg").write_bytes(first_svg)
	(input_path.parent / "endpoint.svg").write_bytes(endpoint_svg)
	(input_path.parent / "methanol.webp").write_bytes(webp)


def main() -> None:
	args = parse_args()
	ferrum = args.ferrum.resolve()
	args.output_dir.mkdir(parents=True, exist_ok=True)
	copy_sources(args.output_dir)
	input_path = args.output_dir / "methanol.json"
	payload = methanol_reaction(OXYGEN)
	input_path.write_bytes(payload)

	inspection = run_reaction(ferrum, "inspect", str(input_path), "--json")
	check_inspection(json.loads(inspection.stdout))
	midpoint = run_reaction(ferrum, "inspect", str(input_path), "--at-ms", "200", "--json")
	midpoint_frame = json.loads(midpoint.stdout)
	check_pose(midpoint_frame, (75, 60), (115, 60))
	if midpoint_frame["highlights"] != [{"kind": "atom", "atom": OXYGEN, "color": "#00aaff"}]:
		raise ValueError("Expected oxygen highlight at the midpoint")
	check_invalid_reference(ferrum, args.output_dir / "invalid_methanol.json")
	write_artifacts(ferrum, input_path)
	print(f"Verified and wrote methanol animation to {args.output_dir}")


if __name__ == "__main__":
	main()
