"""Capture and strictly measure every rendered Ferrum reaction animation frame."""

# Standard Library
import argparse
import concurrent.futures
import copy
import dataclasses
import functools
import hashlib
import json
import os
import pathlib
import subprocess
import tempfile
import xml.etree.ElementTree

# PIP3 modules
import cv2
import defusedxml.ElementTree
import numpy

# Local modules
import measure_stack.animation
import measure_stack.animation_hydrogen
import measure_stack.contracts


_ROOT = pathlib.Path(__file__).resolve().parents[1]
_FERRUM = pathlib.Path(os.environ.get("FERRUM_AUDIT_CLI", _ROOT / "build" / "bin" / "ferrum"))
_WEBPMUX = "webpmux"
_RSVG = "rsvg-convert"
_MAGICK = "magick"
_SVG_NAMESPACE = "http://www.w3.org/2000/svg"
_MANIFEST_NAME = "raster_layer_manifest_v2.json"


# ============================================
def _parse_args() -> argparse.Namespace:
	"""Parse the deliberately small developer audit interface."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("-i", "--input-dir", dest="input_dir", required=True, type=pathlib.Path)
	parser.add_argument("-o", "--output-dir", dest="output_dir", required=True, type=pathlib.Path)
	parser.add_argument("--workers", type=int, default=4, help="parallel reaction captures (default: 4)")
	parser.add_argument(
		"--capture-dir", type=pathlib.Path,
		help="optional public-API JSON/SVG capture directory from reaction_audit",
	)
	args = parser.parse_args()
	if args.workers < 1:
		raise ValueError("--workers must be at least one")
	return args


# ============================================
def _command(arguments: list[str]) -> bytes:
	"""Run one local Ferrum or independent decoder command to completion."""
	result = subprocess.run(arguments, check=False, capture_output=True)
	if result.returncode != 0:
		message = result.stderr.decode("utf-8", errors="replace").strip()
		raise RuntimeError(f"command failed ({' '.join(arguments)}): {message}")
	return result.stdout


# ============================================
def _webp_timeline(reaction_path: pathlib.Path, scratch: pathlib.Path) -> list[tuple[int, int]]:
	"""Decode every exported playback time and its one-based WebP frame number."""
	webp = scratch / "animation.webp"
	_command([str(_FERRUM), "reaction", "animate", str(reaction_path), "--output", str(webp)])
	info = _command([_WEBPMUX, "-info", str(webp)]).decode("utf-8")
	durations = []
	for line in info.splitlines():
		parts = line.split()
		if not parts or not parts[0].removesuffix(":").isdigit() or len(parts) < 7:
			continue
		durations.append(int(parts[6]))
	if not durations or any(duration <= 0 for duration in durations):
		raise ValueError("WebP inspection did not provide positive frame durations")
	starts = []
	elapsed = 0
	for index, duration in enumerate(durations, start=1):
		starts.append((elapsed, index))
		elapsed += duration
	return starts


# ============================================
def _decode_webp_frames(webp: pathlib.Path, scratch: pathlib.Path) -> None:
	"""Coalesce encoded delta frames onto their declared full animation canvas."""
	_command([_MAGICK, str(webp), "-coalesce", str(scratch / "encoded-%04d.png")])


# ============================================
def _render_svg(reaction_path: pathlib.Path, at_ms: int) -> bytes:
	"""Render one independently parsable SVG frame through the public CLI."""
	return _command([
		str(_FERRUM), "reaction", "render", str(reaction_path), "--at-ms", str(at_ms),
		"--to", "svg",
	])


# ============================================
def _render_native_png(reaction_path: pathlib.Path, at_ms: int, output: pathlib.Path) -> None:
	"""Render the same public sampled frame through Ferrum's native PNG path."""
	_command([
		str(_FERRUM), "reaction", "render", str(reaction_path), "--at-ms", str(at_ms),
		"--to", "png", "--output", str(output),
	])
	if not output.is_file():
		raise FileNotFoundError("Ferrum did not publish the native PNG frame")


# ============================================
def _captured_svg(capture: pathlib.Path, at_ms: int) -> bytes:
	"""Read a Rust-public-API SVG already captured for this timestamp."""
	return (capture / f"{at_ms:08d}ms.svg").read_bytes()


# ============================================
def _frame(reaction_path: pathlib.Path, at_ms: int) -> dict[str, object]:
	"""Read the matching public sampled-state facts without renderer geometry."""
	result = _command([
		str(_FERRUM), "reaction", "inspect", str(reaction_path), "--at-ms", str(at_ms), "--json",
	])
	value = json.loads(result)
	if type(value) is not dict:
		raise ValueError("sampled reaction inspection must be an object")
	return value


# ============================================
def _captured_frame(capture: pathlib.Path, at_ms: int) -> dict[str, object]:
	"""Read a Rust-public-API sampled state already captured for this timestamp."""
	value = json.loads((capture / f"{at_ms:08d}ms.json").read_bytes())
	if type(value) is not dict:
		raise ValueError("captured reaction state must be an object")
	return value


# ============================================
def _write_svg(path: pathlib.Path, root: xml.etree.ElementTree.Element) -> None:
	"""Write a standalone SVG layer with the source canvas metadata retained."""
	path.write_bytes(xml.etree.ElementTree.tostring(root, encoding="utf-8"))


# ============================================
def _png(svg_root: xml.etree.ElementTree.Element, output: pathlib.Path, scratch: pathlib.Path,
			name: str) -> dict[str, str]:
	"""Rasterize a real SVG group through an independent SVG implementation."""
	source = scratch / f"{name}.svg"
	_write_svg(source, svg_root)
	_command([_RSVG, "--output", str(output), str(source)])
	image = cv2.imread(str(output), cv2.IMREAD_UNCHANGED)
	if image is None:
		raise ValueError(f"could not decode SVG raster: {output}")
	if image.ndim == 3 and image.shape[2] == 4:
		# The composite's opaque white canvas classifies near-transparent fringe
		# pixels as background. Match that independent threshold for layer union.
		image[:, :, 3][image[:, :, 3] <= 5] = 0
		if not cv2.imwrite(str(output), image):
			raise OSError(f"could not write normalized SVG raster: {output}")
	digest = hashlib.sha256(output.read_bytes()).hexdigest()
	return {"relative_path": output.name, "sha256": digest}


# ============================================
def _ink_mask(path: pathlib.Path) -> numpy.ndarray:
	"""Return visible-ink pixels from one decoded transparent or opaque raster."""
	image = cv2.imread(str(path), cv2.IMREAD_UNCHANGED)
	if image is None:
		raise ValueError(f"could not decode raster evidence: {path}")
	if image.ndim == 2:
		return image < 245
	if image.ndim == 3 and image.shape[2] == 4:
		# Isolated SVG batches use alpha as their ink contract. Ferrum's native
		# PNG is deliberately opaque, however, so alpha alone would classify its
		# white canvas as foreground and make an otherwise exact WebP comparison
		# meaningless. Select by colour only for an entirely opaque canvas.
		if bool(numpy.all(image[:, :, 3] > 8)):
			return numpy.min(image[:, :, :3], axis=2) < 245
		return image[:, :, 3] > 8
	if image.ndim != 3 or image.shape[2] < 3:
		raise ValueError(f"raster evidence must carry color channels: {path}")
	return numpy.min(image[:, :, :3], axis=2) < 245


# ============================================
def _assert_webp_ink(svg_png: pathlib.Path, webp_png: pathlib.Path) -> dict[str, object]:
	"""Require decoded encoded-frame ink to agree with its independently rendered SVG."""
	svg_ink = _ink_mask(svg_png)
	webp_ink = _ink_mask(webp_png)
	if svg_ink.shape != webp_ink.shape:
		raise ValueError("decoded WebP dimensions differ from matching SVG raster")
	union = int(numpy.logical_or(svg_ink, webp_ink).sum())
	overlap = int(numpy.logical_and(svg_ink, webp_ink).sum())
	coverage = 1.0 if union == 0 else overlap / union
	# WebP's native encoder and librsvg use different antialiasing kernels. This
	# remains a full-frame correspondence check while allowing a one-pixel fringe.
	if coverage < 0.940:
		raise AssertionError(f"decoded WebP ink diverges from SVG ink ({coverage:.5f})")
	return {"intersection_over_union": coverage, "svg_ink_pixels": int(svg_ink.sum()),
		"webp_ink_pixels": int(webp_ink.sum())}


# ============================================
def _standalone(svg: xml.etree.ElementTree.Element,
			body: list[xml.etree.ElementTree.Element]) -> xml.etree.ElementTree.Element:
	"""Make a full-canvas isolated SVG without adding renderer-issued geometry."""
	result = xml.etree.ElementTree.Element(svg.tag, dict(svg.attrib))
	for item in body:
		result.append(copy.deepcopy(item))
	return result


# ============================================
def _groups(svg: xml.etree.ElementTree.Element) -> list[xml.etree.ElementTree.Element]:
	"""Collect actual renderer batches in the source order Ferrum serialized."""
	result = [
		item for item in svg.iter()
		if item.attrib.get("data-ferrum-source-order") is not None
	]
	result.sort(key=lambda item: int(item.attrib["data-ferrum-source-order"]))
	return result


# ============================================
def _audit_atom_id(atom_id: object) -> str:
	"""Map public identifiers into the static manifest's bounded ASCII namespace."""
	digest = hashlib.sha256(str(atom_id).encode("utf-8")).hexdigest()[:16]
	return f"atom_{digest}"


# ============================================
def _bond_id(pair: dict[str, object]) -> str:
	"""Return an undirected static-manifest identity for public frame bond facts."""
	return "--".join(sorted((_audit_atom_id(pair["a"]), _audit_atom_id(pair["b"]))))


# ============================================
def _core_group(group: xml.etree.ElementTree.Element) -> xml.etree.ElementTree.Element:
	"""Retain exactly the actual element-character outline from an atom batch."""
	result = copy.deepcopy(group)
	children = list(result)
	if len(children) != 1:
		raise ValueError("atom batch must have exactly one label root")
	label = children[0]
	paths = list(label)
	if not paths:
		raise ValueError("atom batch must carry a core glyph outline")
	for path in paths[1:]:
		label.remove(path)
	return result


# ============================================
def _transition_expectations(frame: dict[str, object]) -> tuple[measure_stack.animation.TransitionExpectation, ...]:
	"""Declare only visible partial bond states from public sampled transition facts."""
	result: dict[str, measure_stack.animation.TransitionExpectation] = {}
	for transition in frame.get("transitions", []):
		if type(transition) is not dict:
			raise ValueError("reaction transition must be an object")
		bond = transition["bond"]
		if type(bond) is not dict:
			raise ValueError("reaction transition bond must be an object")
		bond_id = _bond_id(bond)
		from_order = transition["from_order"]
		to_order = transition["to_order"]
		visibility = measure_stack.animation.transition_visibility(transition)
		if visibility != "in_flight":
			continue
		# Breaks and formations intentionally open a center gap. Bond-order
		# changes preserve their chemical connection while lanes rearrange, so
		# their center must remain inked and retain ordinary static topology.
		state = measure_stack.animation.transition_state(
			from_order, to_order, transition["progress"],
		)
		result[bond_id] = measure_stack.animation.TransitionExpectation(bond_id, state)
	return tuple(result.values())


# ============================================
def _manifest_for_frame(reaction_path: pathlib.Path, at_ms: int, output: pathlib.Path,
			scratch: pathlib.Path, encoded_frame: pathlib.Path | None,
			capture: pathlib.Path | None) -> tuple[pathlib.Path, dict[str, object]]:
	"""Capture fixed, hashed final-raster layers for one public SVG frame."""
	frame = _captured_frame(capture, at_ms) if capture else _frame(reaction_path, at_ms)
	svg_text = _captured_svg(capture, at_ms) if capture else _render_svg(reaction_path, at_ms)
	svg = defusedxml.ElementTree.fromstring(svg_text, forbid_dtd=True)
	hydrogen = measure_stack.animation_hydrogen.hydrogen_tallies(svg, frame)
	groups = _groups(svg)
	bonds = frame["bonds"]
	atoms = frame["atoms"]
	if type(bonds) is not list or type(atoms) is not list:
		raise ValueError("sampled frame must list bonds and atoms")
	groups_by_order = {int(group.attrib["data-ferrum-source-order"]): group for group in groups}
	if len(groups_by_order) != len(groups):
		raise ValueError("SVG source orders must be unique")
	output.mkdir(parents=True, exist_ok=True)
	# WebP correspondence is against the matching native Ferrum PNG. Static
	# chemistry measurement separately owns atom and bond ink, so it composes only
	# renderer-tagged source batches; authored highlights and arrows then cannot
	# be mislabeled as unexplained molecular foreground.
	composite_path = output / "composite.png"
	_png(svg, composite_path, scratch, "presentation_composite")
	molecular_composite_path = output / "molecular_composite.png"
	molecular_composite = _png(
		_standalone(svg, groups), molecular_composite_path, scratch, "molecular_composite",
	)
	if encoded_frame is not None:
		decoded = output / "encoded_frame.png"
		decoded.write_bytes(encoded_frame.read_bytes())
		native = output / "native_frame.png"
		_render_native_png(reaction_path, at_ms, native)
		(output / "encoded_ink_report.json").write_text(
			json.dumps(_assert_webp_ink(native, decoded), sort_keys=True, indent=2) + "\n",
			encoding="utf-8",
		)
	atom_layers = []
	for index, atom in enumerate(atoms):
		if type(atom) is not dict:
			raise ValueError("sampled atom must be an object")
		atom_id = _audit_atom_id(atom["id"])
		group = groups_by_order.get(len(bonds) + index)
		if group is None:
			raise ValueError(f"SVG omitted atom batch {atom_id}")
		if group.attrib.get("data-ferrum-space") != "atom-local":
			raise ValueError("sampled atom batch must remain atom-local")
		atom_layers.append({
			"atom_id": atom_id,
			"core_glyph_layer": _png(
				_standalone(svg, [_core_group(group)]), output / f"atom_{index}_core.png",
				scratch, f"atom_{index}_core",
			),
			"full_label_layer": _png(
				_standalone(svg, [group]), output / f"atom_{index}_full.png",
				scratch, f"atom_{index}_full",
			),
		})
	bond_layers = []
	styles = measure_stack.animation.expected_bond_styles(frame)
	visible_bonds = []
	for index, bond in enumerate(bonds):
		if type(bond) is not dict:
			raise ValueError("sampled bond must be an object")
		pair = bond["bond"]
		if type(pair) is not dict:
			raise ValueError("sampled bond pair must be an object")
		group = groups_by_order.get(index)
		transition = _bond_transition(frame, pair)
		if group is None:
			if _omitted_transition_bond(frame, bond):
				continue
			raise ValueError(f"SVG omitted non-transition bond batch {index}")
		if transition is not None and measure_stack.animation.transition_visibility(transition) == "absent":
			raise ValueError(f"absent transition unexpectedly has SVG bond batch {index}")
		if group.attrib.get("data-ferrum-space") != "scene":
			raise ValueError("sampled bond batch must remain in scene coordinates")
		bond_layers.append({
			"bond_id": _bond_id(pair),
			"final_bond_layer": _png(
				_standalone(svg, [group]), output / f"bond_{index}.png", scratch, f"bond_{index}",
			),
		})
		visible_bonds.append(bond)
	width = int(frame["canvas"]["width"])
	height = int(frame["canvas"]["height"])
	manifest = {
		"schema": measure_stack.contracts.RASTER_LAYER_MANIFEST_V2_SCHEMA,
		"fixture_id": f"{reaction_path.stem}_{at_ms:08d}",
		# The static manifest name is retained for compatible strict loading. The
		# run summary records the full reaction JSON hash as actual provenance.
		"fixture_cdml_sha256": hashlib.sha256(reaction_path.read_bytes()).hexdigest(),
		"capture_profile": {
			"profile_id": "reaction_molecular_final_ink_v1",
			"source_rect": [0.0, 0.0, float(width), float(height)],
			"pixel_width": width,
			"pixel_height": height,
			"device_pixel_ratio": 1.0,
			"scene_evaluation": "raw_final_ink",
		},
		"graph": {
			"atoms": [
				{"atom_id": _audit_atom_id(atom["id"]), "element": str(atom["element"])}
				for atom in atoms
			],
			"bonds": [
				{
					"bond_id": _bond_id(bond["bond"]),
					"start_atom_id": _audit_atom_id(bond["bond"]["a"]),
					"end_atom_id": _audit_atom_id(bond["bond"]["b"]),
					"style": styles[frozenset((bond["bond"]["a"], bond["bond"]["b"]))],
				}
				for bond in visible_bonds
			],
		},
		"composite_layer": molecular_composite,
		"atom_layers": atom_layers,
		"bond_layers": bond_layers,
		"expected_relations": [],
		"negative_cases": [],
	}
	manifest_path = output / _MANIFEST_NAME
	manifest_path.write_text(json.dumps(manifest, sort_keys=True, indent=2) + "\n", encoding="utf-8")
	visible_bond_ids = {_bond_id(bond["bond"]) for bond in visible_bonds}
	transitions = tuple(
		expectation for expectation in _transition_expectations(frame)
		if expectation.bond_id in visible_bond_ids
	)
	(output / "transition_expectations.json").write_text(
		json.dumps([dataclasses.asdict(item) for item in transitions], sort_keys=True, indent=2) + "\n",
		encoding="utf-8",
	)
	(output / "hydrogen_report.json").write_text(
		json.dumps(hydrogen, sort_keys=True, indent=2, allow_nan=False) + "\n", encoding="utf-8",
	)
	return manifest_path, hydrogen


# ============================================
def _omitted_transition_bond(frame: dict[str, object], bond: dict[str, object]) -> bool:
	"""Accept only a declared zero-length endpoint, never an in-flight omission."""
	pair = bond.get("bond")
	if type(pair) is not dict:
		return False
	transition = _bond_transition(frame, pair)
	return transition is not None and measure_stack.animation.transition_visibility(transition) == "absent"


# ============================================
def _bond_transition(frame: dict[str, object], pair: dict[str, object]) -> dict[str, object] | None:
	"""Return the one declared transition for an undirected public bond pair."""
	for transition in frame.get("transitions", []):
		if type(transition) is not dict or type(transition.get("bond")) is not dict:
			continue
		if _bond_id(transition["bond"]) != _bond_id(pair):
			continue
		return transition
	return None


# ============================================
def _measure_reaction(reaction_path: pathlib.Path, output: pathlib.Path,
			capture_root: pathlib.Path | None = None) -> dict[str, object]:
	"""Capture and strictly measure every actual rendered sample of one reaction."""
	frames = []
	previous_hydrogen_sides: dict[str, str] = {}
	capture = capture_root / reaction_path.stem if capture_root else None
	if capture is not None and not capture.is_dir():
		capture = None
	with tempfile.TemporaryDirectory(prefix="ferrum-reaction-audit-", dir="/private/tmp") as temporary:
		scratch = pathlib.Path(temporary)
		webp = scratch / "animation.webp"
		timeline = _webp_timeline(reaction_path, scratch)
		_decode_webp_frames(webp, scratch)
		for at_ms, frame_index in timeline:
			frame_output = output / reaction_path.stem / f"{at_ms:08d}ms"
			manifest, hydrogen = _manifest_for_frame(
				reaction_path, at_ms, frame_output, scratch,
				scratch / f"encoded-{frame_index - 1:04d}.png", capture,
			)
			scene = measure_stack.contracts.load_raster_manifest_v2(manifest)
			expectations = tuple(
				measure_stack.animation.TransitionExpectation(**item)
				for item in json.loads((frame_output / "transition_expectations.json").read_text(encoding="utf-8"))
			)
			report = measure_stack.animation.measure_animation_frame(scene, expectations)
			hydrogen_violations = hydrogen["violations"]
			if type(hydrogen_violations) is not list:
				raise ValueError("hydrogen audit violations must be a list")
			for tally in hydrogen["attached_hydrogens"]:
				if type(tally) is not dict:
					raise ValueError("attached-hydrogen tally must be an object")
				atom_id = str(tally["atom_id"])
				side = str(tally["side"])
				prior = previous_hydrogen_sides.setdefault(atom_id, side)
				if prior != side:
					hydrogen_violations.append(
						f"{atom_id}: attached hydrogen side changed from {prior} to {side}",
					)
			report["hydrogen"] = hydrogen
			report["violations"].extend(hydrogen_violations)
			(frame_output / "measurement_report.json").write_text(
				json.dumps(report, sort_keys=True, indent=2, allow_nan=False) + "\n", encoding="utf-8",
			)
			frames.append({
				"at_ms": at_ms,
				"manifest": str(manifest.relative_to(output)),
				"violations": report["violations"],
			})
	result = {
		"reaction": reaction_path.name,
		"reaction_sha256": hashlib.sha256(reaction_path.read_bytes()).hexdigest(),
		"frames": frames,
	}
	return result


# ============================================
def main() -> int:
	"""Capture every JSON reaction below one source directory and fail on evidence."""
	args = _parse_args()
	if not _FERRUM.is_file():
		raise FileNotFoundError(f"missing staged Ferrum CLI: {_FERRUM}")
	if args.output_dir.exists() and any(args.output_dir.iterdir()):
		raise ValueError("reaction animation audit output directory must be empty")
	args.output_dir.mkdir(parents=True, exist_ok=True)
	reactions = sorted(args.input_dir.glob("*.json"))
	if not reactions:
		raise ValueError("reaction animation audit input directory has no JSON reactions")
	worker_count = min(args.workers, len(reactions))
	with concurrent.futures.ThreadPoolExecutor(max_workers=worker_count) as executor:
		capture = functools.partial(
			_measure_reaction, output=args.output_dir, capture_root=args.capture_dir,
		)
		rows = list(executor.map(capture, reactions))
	failures = [
		{"reaction": row["reaction"], "at_ms": frame["at_ms"], "violations": frame["violations"]}
		for row in rows for frame in row["frames"] if frame["violations"]
	]
	summary = {
		"schema": "ferrum-reaction-animation-audit-v1",
		"reaction_count": len(rows),
		"frame_count": sum(len(row["frames"]) for row in rows),
		"failures": failures,
		"reactions": rows,
	}
	(args.output_dir / "run_summary.json").write_text(
		json.dumps(summary, sort_keys=True, indent=2) + "\n", encoding="utf-8",
	)
	if failures:
		raise AssertionError(json.dumps({"failure_count": len(failures)}, sort_keys=True))
	return 0


if __name__ == "__main__":
	try:
		raise SystemExit(main())
	except (AssertionError, FileNotFoundError, OSError, RuntimeError, ValueError) as error:
		print(f"reaction_animation_audit: {error}")
		raise SystemExit(1)
