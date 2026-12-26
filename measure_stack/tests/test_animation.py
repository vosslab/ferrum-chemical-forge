"""Independent final-ink acceptance tests for reaction-transition bond strokes."""

# Standard Library
import dataclasses

# PIP3 modules
import numpy
import pytest

# Local modules
import measure_stack.animation
import measure_stack.contracts
import measure_stack.reaction_animation_audit


# ============================================
def _scene(state: str) -> measure_stack.contracts.SceneLayers:
	"""Build simple actual-raster-shaped positive and negative transition inputs."""
	shape = (100, 180)
	left = numpy.zeros(shape, dtype=bool)
	right = numpy.zeros(shape, dtype=bool)
	left[40:60, 15:27] = True
	right[40:60, 153:165] = True
	footprint = numpy.zeros(shape, dtype=bool)
	if state == "full":
		footprint[48:52, 30:150] = True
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
	assert list(states.values()).count("order_1_2") == 1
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
		_scene("full"), (measure_stack.animation.TransitionExpectation("co", "order_1_2"),),
	)
	assert connected["violations"] == []
	disconnected = measure_stack.animation.measure_animation_frame(
		_scene("split"), (measure_stack.animation.TransitionExpectation("co", "order_1_2"),),
	)
	assert "co: 1<->2 transition lacks one or two connected lanes" in disconnected["violations"]
