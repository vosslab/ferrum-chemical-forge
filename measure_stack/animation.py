"""Independent final-ink checks for Ferrum reaction transition frames."""

# Standard Library
import copy
import dataclasses
import xml.etree.ElementTree
from collections.abc import Mapping, Sequence

# PIP3 modules
import cv2
import numpy

# Local modules
import measure_stack.contracts
import measure_stack.measure


ANIMATION_REPORT_SCHEMA = "ferrum-measure-stack-animation-report-v1"
_STATES = frozenset((
	"full", "split", "order_2_3",
	"order_1_2_single", "order_1_2_pair",
	"order_1_3_single", "order_1_3_triple",
))
_HAWORTH_STYLES = {
	"back": "normal",
	"front_stroke": "haworth-front-stroke",
	"front_wedge": "haworth-front-wedge",
}


@dataclasses.dataclass(frozen=True)
class TransitionExpectation:
	"""Fixture-owned visual state of one changing bond at one sample."""

	bond_id: str
	state: str


# ============================================
def core_group(group: xml.etree.ElementTree.Element, count: int) -> xml.etree.ElementTree.Element:
	"""Retain the core glyphs, excluding superscript charge and attached hydrogens."""
	result = copy.deepcopy(group)
	children = list(result)
	if len(children) != 1:
		raise ValueError("atom batch must have one label root")
	label = children[0]
	paths = list(label)
	if len(paths) < count:
		raise ValueError("atom batch has too few core outline paths")
	for path in paths[count:]:
		label.remove(path)
	return result


# ============================================
def displayed_frame(frame: dict[str, object]) -> dict[str, object]:
	"""Derive the expected visible atoms and bonds from the authored abbreviations."""
	entities = frame.get("entities", [])
	if not entities:
		return frame
	labels = {entity["anchor"]: entity["label"] for entity in entities}
	hidden = {atom for entity in entities for atom in entity.get("members", [])}
	visible = dict(frame)
	atoms = []
	for atom in frame["atoms"]:
		atom_id = atom["id"]
		if atom_id in hidden:
			continue
		if atom_id in labels:
			label = labels[atom_id]
			atom = dict(atom, element=label, explicit_hydrogens=0, core_glyphs=len(label))
		atoms.append(atom)
	visible["atoms"] = atoms
	for field in ("bonds", "transitions"):
		visible[field] = [
			entry for entry in frame.get(field, [])
			if entry["bond"]["a"] not in hidden and entry["bond"]["b"] not in hidden
		]
	return visible


# ============================================
def haworth_skeletal_atom_ids(frame: Mapping[str, object]) -> frozenset[str]:
	"""Saturated, unmarked, neutral Haworth carbons are drawn without a glyph."""
	ring = {
		atom_id for bond in frame["bonds"] if bond.get("haworth") is not None
		for atom_id in (bond["bond"]["a"], bond["bond"]["b"])
	}
	for bond in frame["bonds"]:
		if bond["order"] > 1:
			ring.difference_update((bond["bond"]["a"], bond["bond"]["b"]))
	return frozenset(
		atom["id"] for atom in frame["atoms"]
		if atom["id"] in ring and atom["element"] == "C" and "core_glyphs" not in atom
		and not atom.get("charge") and not atom.get("isotope") and not atom.get("marks")
	)


# ============================================
def expected_bond_styles(frame: dict[str, object]) -> dict[frozenset[str], str]:
	"""Predict the ink to measure from ordered ligands and the sampled page positions."""
	def pair(record: dict) -> frozenset[str]:
		return frozenset((record["bond"]["a"], record["bond"]["b"]))

	styles = {}
	haworth_atoms = set()
	for bond in frame["bonds"]:
		key = pair(bond)
		style = {1: "normal", 2: "double", 3: "triple"}[bond["order"]]
		haworth = bond.get("haworth")
		if haworth is not None:
			if (
				type(haworth) is not str
				or bond["order"] != 1
				or haworth not in _HAWORTH_STYLES
			):
				raise ValueError("Haworth bonds must be single and name a supported face")
			style = _HAWORTH_STYLES[haworth]
			haworth_atoms.update(key)
		styles[key] = style
	# An order change preserves connectivity, but its own lanes cannot
	# carry a wedge. A partial attachment interrupts the entire site.
	disconnected = set()
	changing_order = set()
	for change in frame.get("transitions", []):
		if transition_visibility(change) == "full":
			continue
		if change["from_order"] and change["to_order"]:
			changing_order.add(pair(change))
		else:
			disconnected.update(pair(change))
	positions = {atom["id"]: atom["position"] for atom in frame["atoms"]}
	for site in frame.get("stereo", []):
		if site["kind"] != "tetrahedral":
			continue
		center = site["center"]
		# Haworth faces are authored presentation facts. Reconstructing a
		# tetrahedral carrier at these centers would draw a second wedge.
		if center in haworth_atoms:
			continue
		if center in disconnected:
			continue
		neighbors = [
			ligand["atom"] if isinstance(ligand, dict) else center
			for ligand in site["ligands"]
		]
		for slot, neighbor in enumerate(neighbors):
			key = frozenset((center, neighbor))
			if styles.get(key) != "normal":
				continue
			a, b, c = [positions[atom] for i, atom in enumerate(neighbors) if i != slot]
			area = ((b["x"] - a["x"]) * (c["y"] - a["y"])
				- (b["y"] - a["y"]) * (c["x"] - a["x"]))
			if area == 0:
				continue
			if key in changing_order:
				break
			clockwise = site["parity"] == "clockwise"
			solid = (area > 0) == (clockwise != bool(slot % 2))
			styles[key] = "solid-wedge" if solid else "hashed-wedge"
			break
		else:
			raise ValueError(f"no stereochemical carrier for {center}")
	return styles


# ============================================
def _bond(scene: measure_stack.contracts.SceneLayers, bond_id: str) -> object:
	"""Find one final-ink layer by its stable fixture identity."""
	matches = [bond for bond in scene.bonds if bond.bond_id == bond_id]
	if len(matches) != 1:
		raise ValueError(f"transition bond {bond_id} must occur exactly once")
	return matches[0]


# ============================================
def _bridge_at_bond_center(mask: numpy.ndarray) -> bool:
	"""Return whether one bond-ink component crosses its own projected center.

	Atom glyph centers are unsuitable here. Wide glyphs, clipped tips, and moving
	labels can shift those centers away from the bond's actual geometric middle.
	The test therefore derives its axis and midpoint only from isolated bond ink.
	A full lane crosses that midpoint. The two terminal components of a split lane
	do not. The result also catches a detached bridge island placed at the center.
	"""
	rows, columns = numpy.where(mask)
	if len(rows) < 2:
		return False
	points = numpy.column_stack((rows, columns)).astype(numpy.float64)
	center = points.mean(axis=0)
	centered = points - center
	covariance = centered.T @ centered
	_values, vectors = numpy.linalg.eigh(covariance)
	axis = vectors[:, -1]
	projections = centered @ axis
	middle = (float(projections.min()) + float(projections.max())) / 2.0
	count, labels = cv2.connectedComponents(mask.astype(numpy.uint8), connectivity=8)
	for component in range(1, count):
		component_projection = projections[labels[rows, columns] == component]
		if len(component_projection) and (
			component_projection.min() <= middle <= component_projection.max()
		):
			return True
	return False


# ============================================
def _without_transition_topology(
		violations: list[str], transition_ids: set[str],
		) -> list[str]:
	"""Keep static topology strict except for declared in-flight split strokes."""
	return [
		violation for violation in violations
		if not any(
			violation == f"{bond_id}: final footprint style topology is invalid"
			for bond_id in transition_ids
		)
	]


# ============================================
def transition_state(from_order: int, to_order: int, progress: float) -> str:
	"""Resolve the required topology from the direction and progress of an in-flight bond."""
	if type(progress) not in {int, float} or not numpy.isfinite(progress):
		raise ValueError("transition progress must be finite")
	if not 0.0 <= progress <= 1.0:
		raise ValueError("transition progress must be inside its closed interval")
	if from_order == 0 or to_order == 0:
		return "split"
	orders = tuple(sorted((from_order, to_order)))
	lane_progress = progress if to_order > from_order else 1.0 - progress
	if orders == (1, 2):
		return "order_1_2_single" if lane_progress <= 0.5 else "order_1_2_pair"
	if orders == (1, 3):
		return "order_1_3_single" if lane_progress <= 5.0 / 7.0 else "order_1_3_triple"
	if orders == (2, 3):
		return "order_2_3"
	return "full"


# ============================================
def transition_visibility(transition: object) -> str:
	"""Return whether a declared transition must be absent, full, or in flight.

	A formation is absent only at zero progress and a cleavage is absent only at
	unit progress. Order changes always retain a visible bond. This shared
	classification keeps both SVG audit paths from applying different endpoint
	rules.
	"""
	if not isinstance(transition, Mapping):
		raise ValueError("transition must be an object")
	from_order = transition.get("from_order")
	to_order = transition.get("to_order")
	progress = transition.get("progress")
	if type(from_order) is not int or type(to_order) is not int:
		raise ValueError("transition orders must be integers")
	if from_order < 0 or to_order < 0 or (from_order == 0 and to_order == 0):
		raise ValueError("transition must change at least one positive bond order")
	if type(progress) not in {int, float} or not numpy.isfinite(progress):
		raise ValueError("transition progress must be finite")
	if not 0.0 <= progress <= 1.0:
		raise ValueError("transition progress must be inside its closed interval")
	if (from_order == 0 and progress == 0.0) or (to_order == 0 and progress == 1.0):
		return "absent"
	if 0.0 < progress < 1.0:
		return "in_flight"
	return "full"


# ============================================
def is_zero_length_transition(transition: object) -> bool:
	"""Return whether a formation or cleavage is exactly at its absent endpoint."""
	try:
		visibility = transition_visibility(transition)
	except ValueError:
		return False
	return visibility == "absent"


# ============================================
def _order_transition_topology(
		bond: object, topology: Mapping[str, object], state: str,
		) -> list[str]:
	"""Require renderer-specific connected lanes during an order transition."""
	components = topology["components"]
	lanes = topology["midpoint_lane_count"]
	bridge = _bridge_at_bond_center(bond.footprint_mask)
	if state == "order_1_2_single":
		if bridge and components == 1 and lanes == 1:
			return []
		return [f"{bond.bond_id}: 1<->2 transition requires one connected centered lane"]
	if state == "order_1_2_pair":
		if bridge and components == 2 and lanes == 2:
			return []
		return [f"{bond.bond_id}: 1<->2 transition requires two separated connected lanes"]
	if state == "order_1_3_single":
		if bridge and components == 1 and lanes == 1:
			return []
		return [f"{bond.bond_id}: 1<->3 transition requires one connected centered lane"]
	if state == "order_1_3_triple":
		if bridge and components == 4 and lanes == 2:
			return []
		return [f"{bond.bond_id}: 1<->3 transition requires two outer lanes and split center lane"]
	if state == "order_2_3":
		if bridge and components == 4 and lanes == 2:
			return []
		return [f"{bond.bond_id}: triple-order transition lacks two outer lanes and split center lane"]
	return []


# ============================================
def measure_animation_frame(
		scene: measure_stack.contracts.SceneLayers,
		expectations: Sequence[TransitionExpectation],
		policy: measure_stack.measure.MeasurementPolicy | None = None,
		) -> dict[str, object]:
	"""Measure a transition frame without relaxing terminal alignment policy."""
	policy = measure_stack.measure.MeasurementPolicy() if policy is None else policy
	for expectation in expectations:
		if expectation.state not in _STATES:
			raise ValueError(f"transition {expectation.bond_id} has unsupported state")
	report = measure_stack.measure.measure_scene(scene)
	# Only deliberately severed strokes lack ordinary final-bond topology. A
	# changing 1<->2 or 2<->3 bond stays chemically connected and must continue to
	# satisfy the configured lane predicate on every rendered frame.
	topology_exception_ids = {
		expectation.bond_id for expectation in expectations
		if expectation.state == "split" or expectation.state.startswith("order_")
	}
	failures = _without_transition_topology(
		measure_stack.measure.violations(report, policy), topology_exception_ids,
	)
	reports_by_bond = {item["bond_id"]: item for item in report["bonds"]}
	for expectation in expectations:
		bond = _bond(scene, expectation.bond_id)
		bond_report = reports_by_bond[expectation.bond_id]
		pixels = int(numpy.count_nonzero(bond.footprint_mask))
		bridge = _bridge_at_bond_center(bond.footprint_mask)
		if expectation.state == "full" and not bridge:
			failures.append(f"{expectation.bond_id}: full transition has no center ink")
		if expectation.state == "split" and bridge:
			failures.append(f"{expectation.bond_id}: split transition has center bridge ink")
		if expectation.state == "split" and pixels == 0:
			failures.append(f"{expectation.bond_id}: split transition lost both terminal strokes")
		if expectation.state.startswith("order_"):
			failures.extend(_order_transition_topology(
				bond, bond_report["style_topology"], expectation.state,
			))
			if bond_report["style_topology"]["midpoint_lane_count"] > 1:
				for endpoint in bond_report["endpoints"]:
					if not endpoint.get("skeletal") and endpoint["signed_gap_strokes"] < policy.min_parallel_gap_strokes:
						failures.append(
							f"{expectation.bond_id}: parallel transition lane overlaps or touches target label",
						)
	report["schema"] = ANIMATION_REPORT_SCHEMA
	report["transitions"] = [dataclasses.asdict(expectation) for expectation in expectations]
	report["violations"] = failures
	return report
