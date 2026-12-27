"""Independent SVG-path checks for hydrogen glyphs in reaction animation frames."""

# Standard Library
import re
import xml.etree.ElementTree
from collections.abc import Mapping


HYDROGEN_REPORT_SCHEMA = "ferrum-measure-stack-animation-hydrogen-v1"
_NUMBER = re.compile(r"[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?")
_TRANSLATE = re.compile(
	r"^translate\(([-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?)"
	r"(?:[ ,]([-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?))?\)$",
)


# ============================================
def _atom_groups(svg_root: xml.etree.ElementTree.Element) -> list[xml.etree.ElementTree.Element]:
	"""Return source-ordered atom-local SVG batches from the actual exported SVG."""
	groups = [
		group for group in svg_root.iter()
		if group.attrib.get("data-ferrum-space") == "atom-local"
	]
	groups.sort(key=lambda group: int(group.attrib["data-ferrum-source-order"]))
	return groups


# ============================================
def _paths(group: xml.etree.ElementTree.Element) -> list[xml.etree.ElementTree.Element]:
	"""Return outlined glyph paths in source order for one atom label batch."""
	result = [path for path in group.iter() if path.tag.endswith("path") and "d" in path.attrib]
	if not result:
		raise ValueError("atom label batch has no outlined glyph paths")
	return result


# ============================================
def _bounds(path: xml.etree.ElementTree.Element) -> tuple[float, float, float, float]:
	"""Use the glyph outline coordinate extrema as a stable SVG-space ink proxy."""
	coordinates = [float(value) for value in _NUMBER.findall(path.attrib["d"])]
	if len(coordinates) < 4 or len(coordinates) % 2:
		raise ValueError("outlined glyph path has invalid coordinate pairs")
	columns = coordinates[0::2]
	rows = coordinates[1::2]
	return min(columns), min(rows), max(columns), max(rows)


# ============================================
def _commands(path: xml.etree.ElementTree.Element) -> str:
	"""Return the outline command sequence without trusting renderer metadata."""
	return "".join(re.findall(r"[A-Za-z]", path.attrib["d"]))


# ============================================
def _subscript_value(path: xml.etree.ElementTree.Element) -> int | None:
	"""Recognize the two supported Atkinson Next chemical count outlines.

	Ferrum's current structured chemical profile emits only H2 and H3 labels in
	the reaction corpus.  The distinct outline command prefixes make the
	measurement independent of the sampled chemical facts.  A new digit needs
	an explicit audit signature before it can be accepted.
	"""
	commands = _commands(path)
	# Atkinson Hyperlegible Next's outlined 2 begins with the top horizontal
	# stroke before it curves into the diagonal. The current Ferrum exporter
	# writes that as M-L-Q. Earlier fixture-only evidence accidentally expected
	# an additional line command and therefore rejected real H2 labels.
	if commands.startswith("MLQ"):
		return 2
	if commands.startswith("MQ"):
		return 3
	return None


# ============================================
def _baseline(bounds: tuple[float, float, float, float]) -> float:
	"""Return the lower ink edge in the atom-local coordinate system."""
	baseline = bounds[3]
	return baseline


# ============================================
def _translate(group: xml.etree.ElementTree.Element) -> tuple[float, float]:
	"""Read the renderer's atom-local translation without accepting arbitrary transforms."""
	match = _TRANSLATE.fullmatch(group.attrib.get("transform", ""))
	if match is None:
		raise ValueError("atom label batch lacks a simple translation")
	return float(match.group(1)), float(match.group(2) or "0")


# ============================================
def _frame_atoms(frame: Mapping[str, object]) -> list[Mapping[str, object]]:
	"""Require the public sampled frame's complete atom facts."""
	atoms = frame["atoms"]
	if type(atoms) is not list or any(type(atom) is not dict for atom in atoms):
		raise ValueError("sampled frame atoms must be objects")
	return atoms


# ============================================
def _hydrogen_count(atom: Mapping[str, object]) -> int:
	"""Return the explicit attached-hydrogen count with absent meaning zero."""
	value = atom.get("explicit_hydrogens")
	if value is None:
		return 0
	if type(value) is not int or value < 0:
		raise ValueError("explicit_hydrogens must be a nonnegative integer or null")
	return value


# ============================================
def _cap_reference(
		atoms: list[Mapping[str, object]],
		groups: list[xml.etree.ElementTree.Element],
		) -> tuple[float, float]:
	"""Measure a full-size non-H capital from the same actual SVG sample."""
	references = []
	for atom, group in zip(atoms, groups, strict=True):
		if atom["element"] == "H":
			continue
		core = _bounds(_paths(group)[0])
		references.append((core[3] - core[1], _baseline(core)))
	if not references:
		raise ValueError("hydrogen frame has no non-H capital reference")
	references.sort()
	reference = references[len(references) // 2]
	return reference


# ============================================
def hydrogen_tallies(
		svg_root: xml.etree.ElementTree.Element,
		frame: Mapping[str, object],
		) -> dict[str, object]:
	"""Measure H glyph count, size, baseline, and requested side from an SVG sample.

	The result deliberately uses actual outlined paths. It never receives renderer
	bounds or font metrics. An attached-H label is the glyph path immediately after
	the atom's core element path. A following subscript is excluded from the cap
	height and baseline comparison.
	"""
	atoms = _frame_atoms(frame)
	groups = _atom_groups(svg_root)
	if len(groups) != len(atoms):
		raise ValueError("SVG atom batches do not match sampled frame atoms")
	violations: list[str] = []
	cap_height, cap_baseline = _cap_reference(atoms, groups)
	elemental: list[dict[str, object]] = []
	attached: list[dict[str, object]] = []
	for atom, group in zip(atoms, groups, strict=True):
		atom_id = atom["id"]
		element = atom["element"]
		if type(atom_id) is not str or type(element) is not str:
			raise ValueError("sampled atom identity and element must be strings")
		paths = _paths(group)
		core = _bounds(paths[0])
		core_height = core[3] - core[1]
		if core_height <= 0.0:
			raise ValueError(f"{atom_id}: core glyph has nonpositive height")
		translate_x = _translate(group)[0]
		core_baseline = _baseline(core)
		tolerance = max(1.0, cap_height / 16.0)
		if element == "H":
			if abs(core_height - cap_height) > tolerance:
				violations.append(f"{atom_id}: elemental H height exceeds cap tolerance")
			if abs(core_baseline - cap_baseline) > tolerance:
				violations.append(f"{atom_id}: elemental H baseline exceeds cap tolerance")
			elemental.append({
				"atom_id": atom_id,
				"height": core_height,
				"baseline": core_baseline,
			})
		if _hydrogen_count(atom) == 0:
			continue
		if len(paths) < 2:
			violations.append(f"{atom_id}: attached hydrogen glyph is absent")
			continue
		hydrogen = _bounds(paths[1])
		hydrogen_height = hydrogen[3] - hydrogen[1]
		baseline = _baseline(hydrogen)
		tolerance = max(1.0, core_height / 16.0)
		# Rounded capitals can extend past the flat H caps on the same baseline.
		if hydrogen[2] <= core[0]:
			side = "left"
		elif hydrogen[0] >= core[2]:
			side = "right"
		else:
			side = "above" if hydrogen[1] < core[1] else "below"
		expected_side = atom.get("hydrogen_side")
		if expected_side is not None and expected_side != side:
			violations.append(f"{atom_id}: attached hydrogen side is {side}, expected {expected_side}")
		elif side in ("above", "below") and expected_side is None:
			violations.append(f"{atom_id}: attached hydrogen vertical placement is unrequested")
		if abs(hydrogen_height - core_height) > tolerance:
			violations.append(f"{atom_id}: attached hydrogen height exceeds cap tolerance")
		if expected_side in ("above", "below"):
			core_center_x = (core[0] + core[2]) / 2.0
			hydrogen_center_x = (hydrogen[0] + hydrogen[2]) / 2.0
			if abs(hydrogen_center_x - core_center_x) > tolerance:
				violations.append(f"{atom_id}: attached hydrogen is not centered above or below core")
			gap = core[1] - hydrogen[3] if expected_side == "above" else hydrogen[1] - core[3]
			if gap <= 0.0:
				violations.append(f"{atom_id}: attached hydrogen vertical gap is not clear")
		elif abs(baseline - core_baseline) > tolerance:
			violations.append(f"{atom_id}: attached hydrogen baseline exceeds cap tolerance")
		expected_count = _hydrogen_count(atom)
		observed_count = 1
		if expected_count > 1:
			if len(paths) < 3:
				violations.append(f"{atom_id}: attached hydrogen count subscript is absent")
			else:
				subscript = _bounds(paths[2])
				subscript_height = subscript[3] - subscript[1]
				subscript_baseline = _baseline(subscript)
				observed_count = _subscript_value(paths[2])
				if observed_count is None:
					violations.append(f"{atom_id}: attached hydrogen count outline is unrecognized")
					observed_count = 0
				if subscript_height >= hydrogen_height:
					violations.append(f"{atom_id}: attached hydrogen count is not subscript-sized")
				if subscript_baseline <= baseline + tolerance:
					violations.append(f"{atom_id}: attached hydrogen count is not lowered")
				if observed_count != expected_count:
					violations.append(
						f"{atom_id}: attached hydrogen count is {observed_count}, expected {expected_count}",
					)
		attached.append({
			"atom_id": atom_id,
			"count": observed_count,
			"height": hydrogen_height,
			"baseline": baseline,
			"side": side,
			"x": (hydrogen[0] + hydrogen[2]) / 2.0 + translate_x,
		})
	result = {
		"schema": HYDROGEN_REPORT_SCHEMA,
		"elemental_hydrogens": elemental,
		"attached_hydrogens": attached,
		"expected_elemental_count": sum(atom["element"] == "H" for atom in atoms),
		"observed_elemental_count": len(elemental),
		"expected_attached_label_count": sum(_hydrogen_count(atom) > 0 for atom in atoms),
		"observed_attached_label_count": len(attached),
		"expected_attached_hydrogen_count": sum(_hydrogen_count(atom) for atom in atoms),
		"observed_attached_hydrogen_count": sum(item["count"] for item in attached),
		"violations": violations,
	}
	if result["expected_elemental_count"] != result["observed_elemental_count"]:
		violations.append("elemental hydrogen glyph count does not match sampled atoms")
	if result["expected_attached_label_count"] != result["observed_attached_label_count"]:
		violations.append("attached hydrogen glyph count does not match sampled atoms")
	if result["expected_attached_hydrogen_count"] != result["observed_attached_hydrogen_count"]:
		violations.append("attached hydrogen represented count does not match sampled atoms")
	return result
