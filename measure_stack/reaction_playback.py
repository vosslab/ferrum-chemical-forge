"""Rapid independent all-frame ink audit for Ferrum reaction playback.

The archival reaction-animation audit writes durable PNG manifests for every
sample.  This companion keeps the same measurement policy while holding its
intermediate masks in memory.  It is intended for quick regression evidence
against an already captured public-API reaction run and the matching WebPs.
"""

# Standard Library
import argparse
import concurrent.futures
import copy
import functools
import json
import pathlib
import subprocess
import tempfile
import xml.etree.ElementTree

# PIP3 modules
import cv2
import defusedxml.ElementTree
import numpy
import resvg_py

# Local modules
import measure_stack.animation
import measure_stack.animation_hydrogen
import measure_stack.contracts
import measure_stack.measure


_WEBPMUX = "webpmux"
_MAGICK = "magick"


# ============================================
def _parse_args() -> argparse.Namespace:
	"""Parse the small, reproducible playback-audit interface."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--capture-dir", required=True, type=pathlib.Path)
	parser.add_argument("--webp-dir", required=True, type=pathlib.Path)
	parser.add_argument("--output", required=True, type=pathlib.Path)
	parser.add_argument("--workers", type=int, default=4)
	args = parser.parse_args()
	if args.workers < 1:
		raise ValueError("--workers must be at least one")
	return args


# ============================================
def _command(arguments: list[str]) -> None:
	"""Run one fixed local converter command and surface its diagnostic."""
	result = subprocess.run(arguments, check=False, capture_output=True)
	if result.returncode != 0:
		diagnostic = result.stderr.decode("utf-8", errors="replace").strip()
		raise RuntimeError(f"command failed ({' '.join(arguments)}): {diagnostic}")


# ============================================
def _timeline(webp: pathlib.Path) -> list[tuple[int, int, int]]:
	"""Return every encoded display interval and its zero-based frame number."""
	result = subprocess.run([_WEBPMUX, "-info", str(webp)], check=False, capture_output=True)
	if result.returncode != 0:
		raise RuntimeError(result.stderr.decode("utf-8", errors="replace").strip())
	durations = []
	for line in result.stdout.decode("utf-8", errors="replace").splitlines():
		parts = line.split()
		if parts and parts[0].removesuffix(":").isdigit() and len(parts) >= 7:
			durations.append(int(parts[6]))
	if not durations or any(duration <= 0 for duration in durations):
		raise ValueError(f"{webp}: WebP has no positive frame durations")
	elapsed = 0
	rows = []
	for index, duration in enumerate(durations):
		rows.append((elapsed, elapsed + duration, index))
		elapsed += duration
	return rows


# ============================================
def _encoded_index(timeline: list[tuple[int, int, int]], at_ms: int) -> int:
	"""Return the WebP frame displayed at a public SVG sample time."""
	for start, end, index in timeline:
		if start <= at_ms < end:
			return index
	if at_ms == timeline[-1][1]:
		return timeline[-1][2]
	raise ValueError(f"no encoded WebP frame covers public sample {at_ms} ms")


# ============================================
def _capture_times(capture: pathlib.Path) -> list[int]:
	"""Read one Rust capture directory's actual JSON sample timestamps."""
	result = []
	for path in capture.glob("*.json"):
		stem = path.stem.removesuffix("ms")
		if not stem.isdigit():
			raise ValueError(f"{capture.name}: unexpected capture JSON filename {path.name}")
		result.append(int(stem))
	return sorted(result)


# ============================================
def _capture_summary(capture_dir: pathlib.Path) -> dict[str, list[int]]:
	"""Require the Rust capture receipt and return every promised sample time."""
	path = capture_dir / "capture_summary.json"
	if not path.is_file():
		raise FileNotFoundError(f"missing Rust capture receipt {path}")
	value = json.loads(path.read_text(encoding="utf-8"))
	if type(value) is not dict or type(value.get("reactions")) is not list:
		raise ValueError("Rust capture receipt must list reactions")
	result = {}
	for item in value["reactions"]:
		if type(item) is not dict or type(item.get("name")) is not str:
			raise ValueError("Rust capture receipt reaction must name its capture")
		times = item.get("sample_times_ms")
		if type(times) is not list or not times or any(type(time) is not int or time < 0 for time in times):
			raise ValueError(f"Rust capture receipt has invalid sample times for {item['name']}")
		if item["name"] in result or times != sorted(set(times)):
			raise ValueError("Rust capture receipt must name each reaction once with sorted unique times")
		result[item["name"]] = times
	return result


# ============================================
def _validate_capture(capture: pathlib.Path, expected_times: list[int]) -> None:
	"""Refuse partial public captures before measuring their paired playback."""
	actual_times = _capture_times(capture)
	if actual_times != expected_times:
		raise ValueError(f"{capture.name}: capture samples differ from the Rust receipt")
	for at_ms in expected_times:
		if not (capture / f"{at_ms:08d}ms.svg").is_file():
			raise FileNotFoundError(f"{capture.name}: missing SVG sample at {at_ms} ms")


# ============================================
def _mask(path: pathlib.Path, composite: bool = False) -> numpy.ndarray:
	"""Read actual raster ink, using alpha for isolated layers and RGB for scenes."""
	image = cv2.imread(str(path), cv2.IMREAD_UNCHANGED)
	if image is None:
		raise ValueError(f"cannot decode raster evidence: {path}")
	if image.ndim == 2:
		return image < 245 if composite else image > 8
	if image.ndim != 3 or image.shape[2] not in {3, 4}:
		raise ValueError(f"unsupported raster evidence channels: {path}")
	if composite:
		return numpy.min(image[:, :, :3], axis=2) < 245
	if image.shape[2] == 4:
		return image[:, :, 3] > 8
	return numpy.any(image[:, :, :3] < 245, axis=2)


# ============================================
@functools.lru_cache(maxsize=48)
def _svg_mask(svg: str, composite: bool) -> numpy.ndarray:
	"""Rasterize actual SVG outlines in-process, caching repeated static layers."""
	png = resvg_py.svg_to_bytes(svg_string=svg, skip_system_fonts=True)
	image = cv2.imdecode(numpy.frombuffer(png, numpy.uint8), cv2.IMREAD_UNCHANGED)
	if image is None:
		raise ValueError("independent SVG rasterization produced no image")
	if image.ndim != 3 or image.shape[2] not in {3, 4}:
		raise ValueError("independent SVG rasterization has unsupported channels")
	if composite and image.shape[2] == 4:
		result = (image[:, :, 3] > 8) & (numpy.min(image[:, :, :3], axis=2) < 245)
	elif composite:
		result = numpy.min(image[:, :, :3], axis=2) < 245
	elif image.shape[2] == 4:
		result = image[:, :, 3] > 8
	else:
		result = numpy.any(image[:, :, :3] < 245, axis=2)
	return result


# ============================================
def _raster(root: xml.etree.ElementTree.Element, composite: bool = False) -> numpy.ndarray:
	"""Rasterize only producer SVG paths through an independent SVG engine."""
	svg = xml.etree.ElementTree.tostring(root, encoding="unicode")
	result = _svg_mask(svg, composite)
	return result


# ============================================
def _standalone(root: xml.etree.ElementTree.Element,
			groups: list[xml.etree.ElementTree.Element]) -> xml.etree.ElementTree.Element:
	"""Make a transparent layer SVG from actual serialized source-order groups."""
	result = xml.etree.ElementTree.Element(root.tag, dict(root.attrib))
	for group in groups:
		result.append(copy.deepcopy(group))
	return result


# ============================================
def _groups(root: xml.etree.ElementTree.Element) -> dict[int, xml.etree.ElementTree.Element]:
	"""Return actual SVG batches indexed by their public source order."""
	result = {}
	for group in root.iter():
		value = group.attrib.get("data-ferrum-source-order")
		if value is not None:
			order = int(value)
			if order in result:
				raise ValueError("SVG contains duplicate source orders")
			result[order] = group
	return result


# ============================================
def _core_group(group: xml.etree.ElementTree.Element) -> xml.etree.ElementTree.Element:
	"""Extract the actual core element outline from one atom-local SVG batch."""
	result = copy.deepcopy(group)
	children = list(result)
	if len(children) != 1:
		raise ValueError("atom batch must have one label root")
	label = children[0]
	paths = list(label)
	if not paths:
		raise ValueError("atom batch has no outline paths")
	for path in paths[1:]:
		label.remove(path)
	return result


# ============================================
def _bond_id(pair: dict[str, object]) -> str:
	"""Create a stable undirected ID directly from public atom identifiers."""
	return "--".join(sorted((str(pair["a"]), str(pair["b"]))))


# ============================================
def _transition(frame: dict[str, object], bond: dict[str, object]) -> dict[str, object] | None:
	"""Find the declared transition that owns this public bond, if present."""
	for transition in frame.get("transitions", []):
		if type(transition) is not dict or type(transition.get("bond")) is not dict:
			raise ValueError("sampled transition must contain a bond object")
		if _bond_id(transition["bond"]) == _bond_id(bond["bond"]):
			return transition
	return None


# ============================================
def _omitted_at_zero(frame: dict[str, object], bond: dict[str, object]) -> bool:
	"""Permit a missing batch only at the exact zero-length transition state."""
	transition = _transition(frame, bond)
	if transition is None:
		return False
	return measure_stack.animation.transition_visibility(transition) == "absent"


# ============================================
def _webp_iou(svg_mask: numpy.ndarray, webp_mask: numpy.ndarray) -> float:
	"""Compare independently decoded WebP ink with the matching SVG raster."""
	if svg_mask.shape != webp_mask.shape:
		raise ValueError("decoded WebP and SVG dimensions differ")
	union = int(numpy.count_nonzero(svg_mask | webp_mask))
	if union == 0:
		return 1.0
	value = float(numpy.count_nonzero(svg_mask & webp_mask) / union)
	return value


# ============================================
def _scene(root: xml.etree.ElementTree.Element, frame: dict[str, object]) -> tuple[measure_stack.contracts.SceneLayers,
			list[measure_stack.animation.TransitionExpectation], list[str], frozenset[str]]:
	"""Build strict in-memory independent ink layers for one captured frame."""
	groups = _groups(root)
	atoms = frame["atoms"]
	bonds = frame["bonds"]
	if type(atoms) is not list or type(bonds) is not list:
		raise ValueError("sampled frame atoms and bonds must be lists")
	canvas = frame["canvas"]
	width = int(canvas["width"])
	height = int(canvas["height"])
	skeletal_atoms = measure_stack.animation.haworth_skeletal_atom_ids(frame)
	atom_layers = {}
	molecular_groups = []
	for index, atom in enumerate(atoms):
		group = groups.get(len(bonds) + index)
		atom_id = str(atom["id"])
		if atom_id in skeletal_atoms:
			if group is not None:
				raise ValueError(f"skeletal Haworth carbon {atom_id} has an SVG label batch")
			position = atom.get("position")
			if type(position) is not dict:
				raise ValueError(f"skeletal Haworth carbon {atom_id} lacks a position")
			x, y = position.get("x"), position.get("y")
			if type(x) not in {int, float} or type(y) not in {int, float}:
				raise ValueError(f"skeletal Haworth carbon {atom_id} has an invalid position")
			column, row = round(x), round(y)
			if not 0 <= column < width or not 0 <= row < height:
				raise ValueError(f"skeletal Haworth carbon {atom_id} lies outside the canvas")
			vertex = numpy.zeros((height, width), dtype=bool)
			vertex[row, column] = True
			atom_layers[atom_id] = measure_stack.contracts.AtomLayer(
				atom_id, "C", vertex, numpy.zeros_like(vertex), skeletal=True,
			)
			continue
		if group is None or group.attrib.get("data-ferrum-space") != "atom-local":
			raise ValueError(f"atom batch missing or nonlocal at source order {index}")
		core = _raster(_standalone(root, [_core_group(group)]))
		full = _raster(_standalone(root, [group]))
		atom_layers[atom_id] = measure_stack.contracts.AtomLayer(
			atom_id, str(atom["element"]), core, full,
		)
		molecular_groups.append(group)
	bond_layers = []
	styles = measure_stack.animation.expected_bond_styles(frame)
	expectations = []
	omissions = []
	for index, bond in enumerate(bonds):
		group = groups.get(index)
		bond_id = _bond_id(bond["bond"])
		if group is None:
			if _omitted_at_zero(frame, bond):
				omissions.append(bond_id)
				continue
			raise ValueError(f"visible non-substroke bond batch omitted: {bond_id}")
		if group.attrib.get("data-ferrum-space") != "scene":
			raise ValueError(f"bond batch is not scene-local: {bond_id}")
		footprint = _raster(_standalone(root, [group]))
		style = styles[frozenset((bond["bond"]["a"], bond["bond"]["b"]))]
		bond_layers.append(measure_stack.contracts.BondLayer(
			bond_id, str(bond["bond"]["a"]), str(bond["bond"]["b"]), style, footprint,
		))
		molecular_groups.append(group)
		transition = _transition(frame, bond)
		if transition is not None:
			visibility = measure_stack.animation.transition_visibility(transition)
			if visibility == "absent":
				raise ValueError(f"absent transition unexpectedly has SVG bond batch {bond_id}")
			if visibility == "in_flight":
				expectations.append(measure_stack.animation.TransitionExpectation(
					bond_id,
					measure_stack.animation.transition_state(
						transition["from_order"], transition["to_order"], transition["progress"],
					),
				))
	# Chemical alignment admission considers only atom and bond ink.  Highlights
	# and arrows remain in the independently checked full presentation SVG.
	molecular_groups.sort(key=lambda group: int(group.attrib["data-ferrum-source-order"]))
	composite = _raster(_standalone(root, molecular_groups), composite=True)
	profile = measure_stack.contracts.CaptureProfile(
		"reaction-raw-final-ink-v1", (0.0, 0.0, float(width), float(height)),
		width, height, 1.0, "raw_final_ink",
	)
	result = measure_stack.contracts.SceneLayers(
		"ferrum-reaction-playback-v1", composite, atom_layers, tuple(bond_layers), 1.0,
		width, height, capture_profile=profile,
	)
	return result, expectations, omissions, skeletal_atoms


# ============================================
def _audit_reaction(capture: pathlib.Path, webp: pathlib.Path) -> dict[str, object]:
	"""Measure each encoded playback frame against a matching public API capture."""
	frames = []
	previous_sides: dict[str, str] = {}
	with tempfile.TemporaryDirectory(prefix="ferrum-playback-") as temporary:
		scratch = pathlib.Path(temporary)
		_command([_MAGICK, str(webp), "-coalesce", str(scratch / "encoded-%04d.png")])
		timeline = _timeline(webp)
		times = sorted(int(path.stem.removesuffix("ms")) for path in capture.glob("*.json"))
		if not times:
			raise ValueError(f"{capture.name}: capture has no sampled frame JSON")
		last_measurement_key = None
		last_row = None
		unique_svg_count = 0
		reused_svg_count = 0
		for at_ms in times:
			frame_file = capture / f"{at_ms:08d}ms.json"
			svg_file = capture / f"{at_ms:08d}ms.svg"
			if not frame_file.is_file() or not svg_file.is_file():
				raise ValueError(f"{capture.name}: missing public capture at {at_ms} ms")
			frame = json.loads(frame_file.read_text(encoding="utf-8"))
			svg_text = svg_file.read_bytes()
			measurement_facts = dict(frame)
			del measurement_facts["at_ms"]
			measurement_key = (
				svg_text,
				json.dumps(measurement_facts, sort_keys=True, separators=(",", ":")),
			)
			cached_row = last_row if measurement_key == last_measurement_key else None
			reused_svg = cached_row is not None
			if cached_row is None:
				unique_svg_count += 1
				root = defusedxml.ElementTree.fromstring(svg_text, forbid_dtd=True)
				scene, expectations, omissions, skeletal_atoms = _scene(root, frame)
				report = measure_stack.animation.measure_animation_frame(scene, expectations)
				visible_frame = dict(frame)
				visible_frame["atoms"] = [
					atom for atom in frame["atoms"] if atom["id"] not in skeletal_atoms
				]
				hydrogen = measure_stack.animation_hydrogen.hydrogen_tallies(root, visible_frame)
				cached_row = (scene, report, hydrogen, omissions)
				last_measurement_key = measurement_key
				last_row = cached_row
			else:
				reused_svg_count += 1
			scene, report, hydrogen, omissions = cached_row
			violations = list(report["violations"])
			violations.extend(hydrogen["violations"])
			for tally in hydrogen["attached_hydrogens"]:
				atom_id = str(tally["atom_id"])
				side = str(tally["side"])
				prior = previous_sides.setdefault(atom_id, side)
				if prior != side:
					violations.append(f"{atom_id}: attached hydrogen side changed from {prior} to {side}")
			frame_index = _encoded_index(timeline, at_ms)
			webp_mask = _mask(scratch / f"encoded-{frame_index:04d}.png", composite=True)
			full_svg_mask = _raster(root, composite=True)
			iou = _webp_iou(full_svg_mask, webp_mask)
			if iou < 0.940:
				violations.append(f"decoded WebP ink differs from independent SVG raster ({iou:.5f})")
			frames.append({
				"at_ms": at_ms,
				"encoded_frame_index": frame_index,
				"reused_identical_svg_measurement": reused_svg,
				"webp_iou": iou,
				"omitted_substroke_bonds": omissions,
				"violations": violations,
			})
	result = {
		"reaction": capture.name,
		"webp": webp.name,
		"frame_count": len(frames),
		"unique_svg_count": unique_svg_count,
		"reused_identical_svg_count": reused_svg_count,
		"frames": frames,
	}
	return result


# ============================================
def main() -> int:
	"""Audit every captured gallery reaction and write one compact JSON receipt."""
	args = _parse_args()
	if args.output.exists():
		raise ValueError(f"output report already exists: {args.output}")
	expected_captures = _capture_summary(args.capture_dir)
	captures = sorted(path for path in args.capture_dir.iterdir() if path.is_dir())
	if not captures:
		raise ValueError("capture directory has no reaction subdirectories")
	if {capture.name for capture in captures} != set(expected_captures):
		raise ValueError("capture directories differ from the Rust capture receipt")
	work = []
	for capture in captures:
		_validate_capture(capture, expected_captures[capture.name])
		webp = args.webp_dir / f"{capture.name}.webp"
		if not webp.is_file():
			raise FileNotFoundError(f"missing playback WebP: {webp}")
		work.append((capture, webp))
	with concurrent.futures.ThreadPoolExecutor(max_workers=min(args.workers, len(work))) as executor:
		rows = list(executor.map(lambda item: _audit_reaction(*item), work))
	failures = [
		{"reaction": row["reaction"], "at_ms": frame["at_ms"], "violations": frame["violations"]}
		for row in rows for frame in row["frames"] if frame["violations"]
	]
	report = {
		"schema": "ferrum-reaction-playback-audit-v1",
		"reaction_count": len(rows),
		"frame_count": sum(row["frame_count"] for row in rows),
		"reactions": rows,
		"failures": failures,
	}
	args.output.write_text(json.dumps(report, sort_keys=True, indent=2) + "\n", encoding="utf-8")
	if failures:
		raise AssertionError(f"reaction playback audit found {len(failures)} failing frames")
	return 0


# ============================================
if __name__ == "__main__":
	try:
		raise SystemExit(main())
	except Exception as error:
		print(f"reaction playback audit: {error}")
		raise SystemExit(1) from error
