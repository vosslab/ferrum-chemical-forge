"""Independent final-ink acceptance tests for reaction-transition bond strokes."""

# Standard Library
import dataclasses

# PIP3 modules
import defusedxml.ElementTree
import numpy
import pytest

# Local modules
import measure_stack.animation
import measure_stack.animation_svg
import measure_stack.contracts
import measure_stack.reaction_animation_audit


# ============================================
def _scene(state: str) -> measure_stack.contracts.SceneLayers:
	"""Build simple actual-raster-shaped positive and negative transition inputs."""
	shape = (100, 180)
	left = numpy.zeros(shape, dtype=bool)
	right = numpy.zeros(shape, dtype=bool)
	left[30:70, 15:27] = True
	right[30:70, 153:165] = True
	footprint = numpy.zeros(shape, dtype=bool)
	if state in {"full", "single"}:
		footprint[48:52, 30:150] = True
	if state == "pair":
		footprint[46:50, 30:150] = True
		footprint[52:56, 30:150] = True
	if state == "triple_split":
		footprint[42:46, 30:150] = True
		footprint[58:62, 30:150] = True
		footprint[48:52, 30:80] = True
		footprint[48:52, 100:150] = True
	if state == "split":
		footprint[48:52, 30:80] = True
		footprint[48:52, 100:150] = True
	atoms = {
		"left": measure_stack.contracts.AtomLayer("left", "C", left, left.copy()),
		"right": measure_stack.contracts.AtomLayer("right", "O", right, right.copy()),
	}
	bond = measure_stack.contracts.BondLayer("co", "left", "right", "normal", footprint)
	return measure_stack.contracts.SceneLayers(
		"synthetic-animation", left | right | footprint, atoms, (bond,), 1.0,
		shape[1], shape[0],
	)


# ============================================
def _measure(state: str) -> dict[str, object]:
	"""Measure one declared transition state through the public audit function."""
	return measure_stack.animation.measure_animation_frame(
		_scene(state), (measure_stack.animation.TransitionExpectation("co", state),),
	)


# ============================================
def test_split_transition_allows_center_gap_but_keeps_terminal_alignment() -> None:
	"""An intended center split does not suppress strict endpoint checks."""
	report = _measure("split")
	assert report["schema"] == measure_stack.animation.ANIMATION_REPORT_SCHEMA
	assert report["violations"] == []


# ============================================
def test_split_transition_rejects_a_center_bridge() -> None:
	"""A declared snap cannot conceal a still-connected stroke at its center."""
	scene = _scene("split")
	footprint = scene.bonds[0].footprint_mask.copy()
	footprint[48:52, 87:94] = True
	altered = dataclasses.replace(
		scene,
		composite=scene.composite | footprint,
		bonds=(dataclasses.replace(scene.bonds[0], footprint_mask=footprint),),
	)
	report = measure_stack.animation.measure_animation_frame(
		altered, (measure_stack.animation.TransitionExpectation("co", "split"),),
	)
	assert "co: split transition has center bridge ink" in report["violations"]


# ============================================
def test_center_bridge_uses_the_bond_footprint_not_glyph_centroids() -> None:
	"""A skewed label layout cannot turn a valid terminal gap into a bridge."""
	mask = numpy.zeros((80, 180), dtype=bool)
	mask[38:42, 30:78] = True
	mask[38:42, 102:150] = True
	# Deliberately skewed atom cores would place their midpoint in the left
	# terminal. The footprint-derived midpoint remains in the actual open gap.
	assert not measure_stack.animation._bridge_at_bond_center(mask)
	mask[38:42, 84:96] = True
	assert measure_stack.animation._bridge_at_bond_center(mask)


# ============================================
def test_split_transition_rejects_glyph_detachment() -> None:
	"""Transition topology cannot waive a visible gap at either glyph."""
	scene = _scene("split")
	footprint = scene.bonds[0].footprint_mask.copy()
	footprint[:, :55] = False
	altered = dataclasses.replace(
		scene,
		composite=scene.atoms["left"].full_label_mask | scene.atoms["right"].full_label_mask | footprint,
		bonds=(dataclasses.replace(scene.bonds[0], footprint_mask=footprint),),
	)
	report = measure_stack.animation.measure_animation_frame(
		altered, (measure_stack.animation.TransitionExpectation("co", "split"),),
	)
	assert any("detached" in item or "nonfinite" in item for item in report["violations"])


# ============================================
def test_full_transition_and_unknown_expectation_are_enforced() -> None:
	"""The audit distinguishes a joined bond from an unsupported declaration."""
	assert _measure("full")["violations"] == []
	with pytest.raises(ValueError, match="unsupported"):
		measure_stack.animation.measure_animation_frame(
			_scene("full"), (measure_stack.animation.TransitionExpectation("co", "unknown"),),
		)


# ============================================
def test_order_change_expectations_remain_connected() -> None:
	"""Only formation or breaking transitions authorize split topology."""
	frame = {
		"transitions": [
			{"progress": 0.5, "bond": {"a": "a", "b": "b"}, "from_order": 0, "to_order": 1},
			{"progress": 0.5, "bond": {"a": "c", "b": "d"}, "from_order": 1, "to_order": 2},
			{"progress": 0.5, "bond": {"a": "e", "b": "f"}, "from_order": 3, "to_order": 2},
		],
	}
	states = {
		item.bond_id: item.state
		for item in measure_stack.reaction_animation_audit._transition_expectations(frame)
	}
	assert list(states.values()).count("split") == 1
	assert list(states.values()).count("order_1_2_single") == 1
	assert list(states.values()).count("order_2_3") == 1


# ============================================
def test_endpoint_transitions_keep_static_bonds_out_of_partial_expectations() -> None:
	"""Only a strictly interior progress value asks for transition topology."""
	frame = {
		"transitions": [
			{"progress": 0.0, "bond": {"a": "a", "b": "b"}, "from_order": 1, "to_order": 0},
			{"progress": 1.0, "bond": {"a": "c", "b": "d"}, "from_order": 0, "to_order": 1},
			{"progress": 0.5, "bond": {"a": "e", "b": "f"}, "from_order": 1, "to_order": 0},
		],
	}
	expectations = measure_stack.reaction_animation_audit._transition_expectations(frame)
	assert len(expectations) == 1
	assert expectations[0].state == "split"


# ============================================
def test_order_change_rejects_a_center_split() -> None:
	"""A 1<->2 transition remains connected even while its lanes separate."""
	connected = measure_stack.animation.measure_animation_frame(
		_scene("full"), (measure_stack.animation.TransitionExpectation("co", "order_1_2_single"),),
	)
	assert connected["violations"] == []
	disconnected = measure_stack.animation.measure_animation_frame(
		_scene("split"), (measure_stack.animation.TransitionExpectation("co", "order_1_2_single"),),
	)
	assert "co: 1<->2 transition requires one connected centered lane" in disconnected["violations"]


# ============================================
@pytest.mark.parametrize(("from_order", "to_order", "progress", "expected"), [
	(1, 2, 0.5, "order_1_2_single"),
	(1, 2, 0.5001, "order_1_2_pair"),
	(2, 1, 0.5, "order_1_2_single"),
	(2, 1, 0.4999, "order_1_2_pair"),
	(1, 3, 5.0 / 7.0, "order_1_3_single"),
	(1, 3, 0.72, "order_1_3_triple"),
	(3, 1, 2.0 / 7.0, "order_1_3_single"),
	(3, 1, 0.27, "order_1_3_triple"),
])
def test_compact_lane_declaration_uses_direction_and_inclusive_threshold(
		from_order: int, to_order: int, progress: float, expected: str,
		) -> None:
	"""The public state declares Ferrum's forward and reverse lane topology."""
	assert measure_stack.animation.transition_state(from_order, to_order, progress) == expected


# ============================================
@pytest.mark.parametrize(("scene_state", "expectation_state"), [
	("single", "order_1_2_single"),
	("pair", "order_1_2_pair"),
	("single", "order_1_3_single"),
	("triple_split", "order_1_3_triple"),
	("triple_split", "order_2_3"),
])
def test_declared_order_topologies_accept_only_their_final_ink(
		scene_state: str, expectation_state: str,
		) -> None:
	"""Every accepted lane declaration has the exact connected pixel topology."""
	report = measure_stack.animation.measure_animation_frame(
		_scene(scene_state), (measure_stack.animation.TransitionExpectation("co", expectation_state),),
	)
	assert report["violations"] == []


# ============================================
@pytest.mark.parametrize(("scene_state", "expectation_state", "message"), [
	("pair", "order_1_2_single", "co: 1<->2 transition requires one connected centered lane"),
	("single", "order_1_2_pair", "co: 1<->2 transition requires two separated connected lanes"),
	("triple_split", "order_1_3_single", "co: 1<->3 transition requires one connected centered lane"),
	("pair", "order_1_3_triple", "co: 1<->3 transition requires two outer lanes and split center lane"),
	("pair", "order_2_3", "co: triple-order transition lacks two outer lanes and split center lane"),
])
def test_declared_order_topologies_reject_missing_or_incorrect_lanes(
		scene_state: str, expectation_state: str, message: str,
		) -> None:
	"""A broad dark band, omitted lane, or wrong split cannot satisfy a declaration."""
	report = measure_stack.animation.measure_animation_frame(
		_scene(scene_state), (measure_stack.animation.TransitionExpectation("co", expectation_state),),
	)
	assert message in report["violations"]


# ============================================
def test_parallel_transition_keeps_strict_label_clearance() -> None:
	"""Separating lanes never waives the endpoint clearance rule."""
	scene = _scene("pair")
	footprint = scene.bonds[0].footprint_mask.copy()
	footprint[:, 27:30] = footprint[:, 30:33]
	altered = dataclasses.replace(
		scene,
		composite=scene.atoms["left"].full_label_mask | scene.atoms["right"].full_label_mask | footprint,
		bonds=(dataclasses.replace(scene.bonds[0], footprint_mask=footprint),),
	)
	report = measure_stack.animation.measure_animation_frame(
		altered, (measure_stack.animation.TransitionExpectation("co", "order_1_2_pair"),),
	)
	assert "co: parallel transition lane overlaps or touches target label" in report["violations"]


# ============================================
@pytest.mark.parametrize(("attachment", "anchor_x", "span"), [
	("first", 15, (10, 20)), ("last", 35, (30, 40)), ("center", 25, (10, 40)),
	(None, 25, (10, 40)),
])
def test_entity_attachment_measures_the_anchored_ink(
		attachment: str | None, anchor_x: int, span: tuple[int, int]) -> None:
	"""An even-length label can dock at either terminal glyph or between them."""
	svg = defusedxml.ElementTree.fromstring(
		'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 40"><g><g>'
		'<path d="M10 10h10v20h-10z"/><path d="M30 10h10v20h-10z"/>'
		'<path d="M45 5h5v3h-5z"/></g></g></svg>'
	)
	atom = {"id": "group", "core_glyphs": 2, "position": {"x": anchor_x, "y": 20}}
	if attachment:
		atom["entity_attachment"] = attachment
	layer = measure_stack.animation_svg.core_layer(svg, svg[0], atom)
	rows, columns = numpy.where(measure_stack.animation_svg.raster(layer))
	assert (columns.min(), columns.max() + 1) == span
	assert (rows.min(), rows.max() + 1) == (10, 30)
	# The complete mask continues to include the superscript charge.
	assert measure_stack.animation_svg.raster(svg)[6, 47]
	atom["position"]["y"] += 7
	with pytest.raises(ValueError, match="attachment ink misses the sampled anchor"):
		measure_stack.animation_svg.core_layer(svg, svg[0], atom)
