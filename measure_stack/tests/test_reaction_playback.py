"""Focused contract tests for the fast independent reaction playback audit."""

# Standard Library
import json
import pathlib

# PIP3 modules
import pytest

# Local modules
import measure_stack.animation
import measure_stack.reaction_playback


# ============================================
def _bond() -> dict[str, object]:
	"""Return one public sampled bond fact."""
	result = {"bond": {"a": "water/o", "b": "water/h"}, "order": 1}
	return result


# ============================================
def _frame(progress: float) -> dict[str, object]:
	"""Return a minimal transition frame whose bond is intentionally absent."""
	result = {
		"transitions": [{
			"bond": {"a": "water/h", "b": "water/o"},
			"from_order": 1,
			"to_order": 0,
			"progress": progress,
		}],
	}
	return result


# ============================================
def test_missing_transition_ink_is_legal_only_at_exact_zero_length() -> None:
	"""Positive split fragments always require their two visible attached halves."""
	assert measure_stack.reaction_playback._omitted_at_zero(_frame(1.0), _bond())
	assert not measure_stack.reaction_playback._omitted_at_zero(_frame(0.999), _bond())
	with pytest.raises(ValueError, match="closed interval"):
		measure_stack.reaction_playback._omitted_at_zero(_frame(1.001), _bond())
	order_change = _frame(1.0)
	order_change["transitions"][0]["to_order"] = 2
	assert not measure_stack.reaction_playback._omitted_at_zero(order_change, _bond())


# ============================================
def test_formation_omission_is_legal_only_at_its_initial_endpoint() -> None:
	"""Formation uses progress zero as its only absent-bond state."""
	frame = _frame(0.0)
	frame["transitions"][0]["from_order"] = 0
	frame["transitions"][0]["to_order"] = 1
	assert measure_stack.reaction_playback._omitted_at_zero(frame, _bond())
	frame["transitions"][0]["progress"] = -0.1
	with pytest.raises(ValueError, match="closed interval"):
		measure_stack.reaction_playback._omitted_at_zero(frame, _bond())


# ============================================
def test_coalesced_webp_interval_covers_each_public_sample_time() -> None:
	"""A held encoded WebP frame remains the display reference until its end."""
	timeline = [(0, 40, 0), (40, 160, 1), (160, 200, 2)]
	assert measure_stack.reaction_playback._encoded_index(timeline, 0) == 0
	assert measure_stack.reaction_playback._encoded_index(timeline, 119) == 1
	assert measure_stack.reaction_playback._encoded_index(timeline, 200) == 2


# ============================================
def test_bond_identity_is_undirected_for_svg_order_variation() -> None:
	"""Renderer ordering cannot hide a transition by reversing its public pair."""
	assert measure_stack.reaction_playback._bond_id({"a": "water/o", "b": "water/h"}) == (
		"water/h--water/o"
	)


# ============================================
def test_order_transition_declarations_preserve_connected_topology() -> None:
	"""Order changes receive their own topology rather than the split exception."""
	assert measure_stack.animation.transition_state(1, 2, 0.8) == "order_1_2_pair"
	assert measure_stack.animation.transition_state(3, 1, 0.8) == "order_1_3_single"
	assert measure_stack.animation.transition_state(2, 3, 0.8) == "order_2_3"


# ============================================
def test_capture_receipt_rejects_missing_sample(tmp_path: pathlib.Path) -> None:
	"""A capture receipt names every required public SVG/JSON sample."""
	(tmp_path / "reaction").mkdir()
	(tmp_path / "reaction" / "00000000ms.json").write_text("{}", encoding="utf-8")
	(tmp_path / "reaction" / "00000000ms.svg").write_text("<svg/>", encoding="utf-8")
	(tmp_path / "capture_summary.json").write_text(json.dumps({"reactions": [{
		"name": "reaction", "sample_times_ms": [0, 40],
	}]}), encoding="utf-8")
	with pytest.raises(ValueError, match="samples differ"):
		measure_stack.reaction_playback._validate_capture(
			tmp_path / "reaction", measure_stack.reaction_playback._capture_summary(tmp_path)["reaction"],
		)


# ============================================
def test_transition_visibility_keeps_full_endpoint_bonds_visible() -> None:
	"""A cleavage begins full and a formation ends full without split semantics."""
	cleavage = _frame(0.0)["transitions"][0]
	formation = _frame(1.0)["transitions"][0]
	formation["from_order"] = 0
	formation["to_order"] = 1
	assert measure_stack.animation.transition_visibility(cleavage) == "full"
	assert measure_stack.animation.transition_visibility(formation) == "full"
	assert measure_stack.animation.transition_visibility(_frame(1.0)["transitions"][0]) == "absent"
	with pytest.raises(ValueError, match="closed interval"):
		measure_stack.animation.transition_visibility(_frame(1.001)["transitions"][0])
