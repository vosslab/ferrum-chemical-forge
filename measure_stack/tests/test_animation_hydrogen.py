"""Tests for independent reaction-animation hydrogen SVG checks."""

# PIP3 modules
from defusedxml import ElementTree
import pytest

# Local modules
import measure_stack.animation_hydrogen


# ============================================
def _frame(side: str = "left") -> dict[str, object]:
	"""Build public sampled facts for an atom with an attached H and an elemental H."""
	return {"atoms": [
		{"id": "carbon", "element": "C", "explicit_hydrogens": 1, "hydrogen_side": side},
		{"id": "proton", "element": "H", "explicit_hydrogens": None},
	]}


# ============================================
def _svg(
		hydrogen_path: str = "M-20 -10 L-10 -10 L-10 10 L-20 10 Z",
		subscript_path: str | None = None,
		) -> object:
	"""Build ordered outlined labels using only the public SVG structure."""
	subscript = "" if subscript_path is None else '<path d="' + subscript_path + '"/>'
	text = (
		'<svg xmlns="http://www.w3.org/2000/svg"><g data-ferrum-source-order="2" '
		'data-ferrum-space="atom-local" transform="translate(50 30)"><path '
		'd="M0 -10 L10 -10 L10 10 L0 10 Z"/><path d="' + hydrogen_path +
		'"/>' + subscript + '</g><g data-ferrum-source-order="3" data-ferrum-space="atom-local" '
		'transform="translate(90 30)"><path d="M0 -10 L10 -10 L10 10 L0 10 Z"/></g></svg>'
	)
	return ElementTree.fromstring(text)


# ============================================
@pytest.mark.parametrize(("side", "hydrogen_path"), (
	("left", "M-20 -9.8 L-10 -9.8 L-10 10 L-20 10 Z"),
	("above", "M0 -40 L10 -40 L10 -20 L0 -20 Z"),
	("below", "M0 20 L10 20 L10 40 L0 40 Z"),
))
def test_hydrogen_tallies_accepts_matched_attached_and_elemental_hydrogen(
		side: str, hydrogen_path: str) -> None:
	"""Recognize full-size labels across baseline and stacked positions."""
	report = measure_stack.animation_hydrogen.hydrogen_tallies(
		_svg(hydrogen_path), _frame(side),
	)
	assert report["violations"] == []
	assert report["observed_elemental_count"] == 1
	assert report["observed_attached_label_count"] == 1
	assert report["observed_attached_hydrogen_count"] == 1
	assert report["attached_hydrogens"][0]["side"] == side


# ============================================
def test_hydrogen_tallies_rejects_vertical_hydrogen_without_clear_gap() -> None:
	"""An above H must remain visibly separate from its core glyph."""
	report = measure_stack.animation_hydrogen.hydrogen_tallies(
		_svg("M0 -30 L10 -30 L10 -10 L0 -10 Z"), _frame("above"),
	)
	assert any("vertical gap is not clear" in violation for violation in report["violations"])


# ============================================
def test_hydrogen_tallies_preserves_subscript_represented_count() -> None:
	"""A real Atkinson-style H3 outline accurately represents three H atoms."""
	frame = _frame()
	frame["atoms"][0]["explicit_hydrogens"] = 3
	report = measure_stack.animation_hydrogen.hydrogen_tallies(
		_svg(subscript_path="M-5 20 Q-4 15 -3 20 Q-2 25 -1 20 Z"), frame,
	)
	assert report["expected_attached_label_count"] == 1
	assert report["expected_attached_hydrogen_count"] == 3
	assert report["observed_attached_hydrogen_count"] == 3
	assert report["violations"] == []
	assert report["attached_hydrogens"][0]["side"] == "left"


# ============================================
def test_hydrogen_tallies_recognizes_real_atkinson_h2_outline() -> None:
	"""The H2 outline begins M-L-Q in actual exported Ferrum SVG files."""
	frame = _frame()
	frame["atoms"][0]["explicit_hydrogens"] = 2
	report = measure_stack.animation_hydrogen.hydrogen_tallies(
		_svg(subscript_path=(
			"M41.194 23.472 L41.194 21.444 Q44.262 19.182 46.42 17.31 "
			"Q48.578 15.438 49.735 13.787 L53.7 21.392 Z"
		)),
		frame,
	)
	assert report["observed_attached_hydrogen_count"] == 2
	assert report["violations"] == []


# ============================================
def test_hydrogen_tallies_rejects_side_height_and_baseline_errors() -> None:
	"""The audit rejects the three visual failures readers immediately notice."""
	report = measure_stack.animation_hydrogen.hydrogen_tallies(
		_svg("M20 10 L30 10 L30 50 L20 50 Z"), _frame(),
	)
	assert any("side" in violation for violation in report["violations"])
	assert any("height" in violation for violation in report["violations"])
	assert any("baseline" in violation for violation in report["violations"])


# ============================================
def test_hydrogen_tallies_rejects_missing_or_wrong_subscript() -> None:
	"""The rendered outline, instead of the expected count, determines H2 and H3."""
	frame = _frame()
	frame["atoms"][0]["explicit_hydrogens"] = 2
	missing = measure_stack.animation_hydrogen.hydrogen_tallies(_svg(), frame)
	assert any("subscript is absent" in violation for violation in missing["violations"])
	wrong = measure_stack.animation_hydrogen.hydrogen_tallies(
		_svg(subscript_path="M-5 20 Q-4 15 -3 20 Q-2 25 -1 20 Z"), frame,
	)
	assert any("count is 3, expected 2" in violation for violation in wrong["violations"])


# ============================================
def test_hydrogen_tallies_rejects_raised_or_full_size_subscript() -> None:
	"""A count needs a smaller lowered outline even when it has the right shape."""
	frame = _frame()
	frame["atoms"][0]["explicit_hydrogens"] = 2
	report = measure_stack.animation_hydrogen.hydrogen_tallies(
		_svg(subscript_path="M0 -10 L5 -10 L5 10 Q2 10 0 10 Z"), frame,
	)
	assert any("not subscript-sized" in violation for violation in report["violations"])
	assert any("not lowered" in violation for violation in report["violations"])


# ============================================
def test_hydrogen_tallies_rejects_misplaced_elemental_hydrogen() -> None:
	"""An independently materialized H uses the same cap height and baseline."""
	root = _svg()
	proton = list(root)[1]
	proton[0].attrib["d"] = "M0 0 L10 0 L10 40 L0 40 Z"
	report = measure_stack.animation_hydrogen.hydrogen_tallies(root, _frame())
	assert any("elemental H height" in violation for violation in report["violations"])
	assert any("elemental H baseline" in violation for violation in report["violations"])


# ============================================
def test_hydrogen_tallies_rejects_mismatched_source_order() -> None:
	"""A sampled frame may never silently pair labels with the wrong atoms."""
	root = _svg()
	root.remove(list(root)[1])
	with pytest.raises(ValueError, match="do not match"):
		measure_stack.animation_hydrogen.hydrogen_tallies(root, _frame())
