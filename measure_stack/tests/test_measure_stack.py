"""Synthetic contract and image-metric tests for Ferrum's measurement stack."""

# Standard Library
import dataclasses
import json
import math
import pathlib

# PIP3 modules
import cv2
import numpy

# Local modules
from measure_stack.contracts import (
	AtomLayer,
	BondLayer,
	CaptureProfile,
	RASTER_LAYER_MANIFEST_V2_SCHEMA,
	SceneLayers,
)
from measure_stack.diagnostics import write_diagnostics
from measure_stack.measure import (
	MeasurementPolicy,
	_style_topology,
	measure_scene,
	static_bond_proportion_violations,
	violations,
)


# ============================================
def _style_mask(style: str, good: bool) -> numpy.ndarray:
	"""Create one controlled final footprint for each supported V2 style predicate."""
	mask = numpy.zeros((100, 160), dtype=bool)
	if not good:
		if style == "bold":
			mask[49:51, 26:136] = True
		elif style == "normal":
			mask[42:45, 26:136] = True
			mask[54:57, 26:136] = True
		elif style == "double":
			mask[48:52, 26:136] = True
		elif style == "triple":
			mask[42:45, 26:136] = True
			mask[54:57, 26:136] = True
		elif style == "dashed":
			mask[48:52, 26:136] = True
		elif style in {
			"wavy",
			"solid-wedge",
			"hashed-wedge",
			"haworth-front-stroke",
			"haworth-front-wedge",
		}:
			mask[48:52, 26:136] = True
			if style == "haworth-front-stroke":
				mask[:, :] = False
				mask[48:52, 26:70] = True
				mask[48:52, 76:136] = True
		return mask
	if style == "normal":
		mask[48:52, 26:136] = True
	elif style == "bold":
		mask[45:55, 26:136] = True
	elif style == "double":
		mask[42:45, 26:136] = True
		mask[54:57, 26:136] = True
	elif style == "triple":
		mask[39:42, 26:136] = True
		mask[48:51, 26:136] = True
		mask[57:60, 26:136] = True
	elif style == "dashed":
		for left, right in ((26, 50), (61, 88), (99, 136)):
			mask[48:52, left:right] = True
	elif style == "wavy":
		points = numpy.array([
			(26, 50), (40, 43), (54, 57), (68, 43), (82, 57),
			(96, 43), (110, 57), (124, 43), (136, 50),
		], dtype=numpy.int32)
		cv2.polylines(mask.view(numpy.uint8), [points], False, 1, thickness=3)
	elif style == "solid-wedge":
		cv2.fillConvexPoly(mask.view(numpy.uint8), numpy.array([(26, 49), (136, 37), (136, 63)], dtype=numpy.int32), 1)
	elif style == "hashed-wedge":
		for index, left in enumerate(range(28, 128, 18)):
			half_height = index + 1
			mask[50 - half_height:51 + half_height, left:left + 11] = True
	elif style == "haworth-front-stroke":
		mask[46:54, 26:136] = True
	elif style == "haworth-front-wedge":
		cv2.fillConvexPoly(mask.view(numpy.uint8), numpy.array([(26, 49), (136, 37), (136, 63)], dtype=numpy.int32), 1)
	else:
		raise AssertionError(f"test does not cover style {style}")
	return mask


# ============================================
def _style_scene(style: str, good: bool) -> SceneLayers:
	"""Build a direct V2 scene with complete masks, independent of old manifests."""
	shape = (100, 160)
	core_a = numpy.zeros(shape, dtype=bool)
	core_b = numpy.zeros(shape, dtype=bool)
	core_a[40:60, 12:22] = True
	core_b[40:60, 138:148] = True
	footprint = _style_mask(style, good)
	if style == "hashed-wedge":
		# Vertical stereobonds widen horizontally, even when all hashes
		# have exactly the same height.
		core_a, core_b, footprint = core_a.T, core_b.T, footprint.T
		shape = footprint.shape
	atoms = {
		"a": AtomLayer("a", "C", core_a, core_a.copy()),
		"b": AtomLayer("b", "O", core_b, core_b.copy()),
	}
	return SceneLayers(
		RASTER_LAYER_MANIFEST_V2_SCHEMA,
		core_a | core_b | footprint,
		atoms,
		(BondLayer("bond", "a", "b", style, footprint),),
		1.0,
		shape[1],
		shape[0],
	)


# ============================================
def _regular_horizontal_scene(gap: int = 7, width: int = 6) -> SceneLayers:
	"""Build fixed-scale alpha evidence for an ordinary labeled horizontal bond."""
	shape = (140, 220)
	core_a = numpy.zeros(shape, dtype=bool)
	core_b = numpy.zeros(shape, dtype=bool)
	core_a[40:88, 12:36] = True
	core_b[40:88, 164:188] = True
	footprint = numpy.zeros(shape, dtype=bool)
	footprint[61:61 + width, 35 + gap:165 - gap] = True
	atoms = {
		"a": AtomLayer("a", "C", core_a, core_a.copy()),
		"b": AtomLayer("b", "O", core_b, core_b.copy()),
	}
	return SceneLayers(
		RASTER_LAYER_MANIFEST_V2_SCHEMA,
		core_a | core_b | footprint,
		atoms,
		(BondLayer("bond", "a", "b", "normal", footprint, footprint.astype(numpy.float64)),),
		1.0,
		shape[1],
		shape[0],
		capture_profile=CaptureProfile(
			"fixed_profile", (0.0, 0.0, 220.0, 140.0), 220, 140, 1.0, "presentation",
		),
	)


# ============================================
def _open_c_endpoint_scene(disconnected: bool) -> SceneLayers:
	"""Build a bond that approaches the open side of a synthetic C glyph."""
	shape = (100, 160)
	core_a = numpy.zeros(shape, dtype=bool)
	# The core is a C whose open right side contains no target-core pixels.
	core_a[30:70, 20:28] = True
	core_a[30:38, 20:48] = True
	core_a[62:70, 20:48] = True
	core_b = numpy.zeros(shape, dtype=bool)
	core_b[40:60, 120:132] = True
	footprint = numpy.zeros(shape, dtype=bool)
	left = 71 if disconnected else 53
	footprint[48:52, left:118] = True
	atoms = {
		"a": AtomLayer("a", "C", core_a, core_a.copy()),
		"b": AtomLayer("b", "O", core_b, core_b.copy()),
	}
	return SceneLayers(
		RASTER_LAYER_MANIFEST_V2_SCHEMA,
		core_a | core_b | footprint,
		atoms,
		(BondLayer("bond", "a", "b", "normal", footprint),),
		1.0,
		shape[1],
		shape[0],
	)


# ============================================
def test_endpoint_connection_uses_the_measured_core_hull_for_open_glyphs() -> None:
	"""A bond can meet the open side of C without hiding a real detached endpoint."""
	connected = measure_scene(_open_c_endpoint_scene(disconnected=False))
	assert not violations(connected, MeasurementPolicy())
	connection = connected["composition"]["expected_endpoint_connections"][0]
	assert connection["target_atom"] == "a"
	assert connection["connected"]
	assert connection["nearest_core_hull_distance_px"] <= connection[
		"maximum_core_hull_distance_px"
	]

	disconnected = measure_scene(_open_c_endpoint_scene(disconnected=True))
	connection = disconnected["composition"]["expected_endpoint_connections"][0]
	assert connection["target_atom"] == "a"
	assert not connection["connected"]
	assert connection["nearest_core_hull_distance_px"] > connection[
		"maximum_core_hull_distance_px"
	]


# ============================================
def _static_violations(scene: SceneLayers) -> list[str]:
	"""Evaluate the same measured endpoints as the two static capture lanes."""
	return static_bond_proportion_violations(scene, measure_scene(scene))


# ============================================
def test_three_pixel_gap_distinguishes_one_and_two_pixel_strokes() -> None:
	"""A three-pixel gap fits the moving C-O bond but detaches a hairline."""
	normal = measure_scene(_regular_horizontal_scene(gap=3, width=2))
	hairline = measure_scene(_regular_horizontal_scene(gap=3, width=1))
	assert not violations(normal, MeasurementPolicy())
	assert any("visibly detached" in item for item in violations(hairline, MeasurementPolicy()))


# ============================================
def test_hatch_lengths_do_not_change_the_measured_stroke_weight() -> None:
	"""Eight-pixel hatches keep their weight as the wedge grows wider."""
	scene = _regular_horizontal_scene(gap=10, width=8)
	footprint = numpy.zeros_like(scene.composite)
	for index, x in enumerate(range(45, 148, 17)):
		height = 3 * (index + 1)
		footprint[64 - height:64 + height, x:x + 8] = True
	bond = BondLayer("bond", "a", "b", "hashed-wedge", footprint)
	ink = footprint | scene.atoms["a"].core_mask | scene.atoms["b"].core_mask
	report = measure_scene(dataclasses.replace(scene, composite=ink, bonds=(bond,)))
	for endpoint in report["bonds"][0]["endpoints"]:
		assert abs(endpoint["bond_stroke_width_px"] - 8) <= 0.5
	assert not violations(report, MeasurementPolicy())


# ============================================
def _solid_wedge_scene(gap: int, reverse: bool = False) -> SceneLayers:
	"""Place a narrow wedge between two bonds of different stroke widths."""
	shape = (152, 368)
	atoms = {}
	for atom_id, left in (("left", 16), ("a", 104), ("b", 240), ("right", 328)):
		core = numpy.zeros(shape, dtype=bool)
		core[48:104, left:left + 24] = True
		atoms[atom_id] = AtomLayer(atom_id, "C", core, core.copy())
	left_stroke = numpy.zeros(shape, dtype=bool)
	right_stroke = numpy.zeros(shape, dtype=bool)
	left_stroke[74:78, 45:99] = True
	right_stroke[72:80, 269:323] = True
	wedge = numpy.zeros(shape, dtype=bool)
	tip, base = (240 - gap, 127 + gap) if reverse else (127 + gap, 240 - gap)
	vertices = numpy.array([(tip, 76), (base, 73), (base, 79)], dtype=numpy.int32)
	cv2.fillConvexPoly(wedge.view(numpy.uint8), vertices, 1)
	composite = left_stroke | right_stroke | wedge
	for atom in atoms.values():
		composite |= atom.full_label_mask
	return SceneLayers(
		RASTER_LAYER_MANIFEST_V2_SCHEMA,
		composite,
		atoms,
		(
			BondLayer("left-bond", "left", "a", "normal", left_stroke),
			BondLayer("wedge", "a", "b", "solid-wedge", wedge),
			BondLayer("right-bond", "b", "right", "normal", right_stroke),
		),
		1.0,
		shape[1],
		shape[0],
	)


# ============================================
def test_solid_wedge_uses_incident_normal_stroke_weight_in_either_direction() -> None:
	"""Ordinary neighboring ink supplies the physical reference at both wedge ends."""
	policy = MeasurementPolicy()
	for reverse in (False, True):
		report = measure_scene(_solid_wedge_scene(gap=8, reverse=reverse))
		assert not violations(report, policy)
		left, wedge, right = report["bonds"]
		for endpoint in wedge["endpoints"]:
			assert endpoint["signed_gap_px"] == 8
			assert endpoint["bond_stroke_width_px"] < 8 / policy.max_gap_strokes
			assert endpoint["gap_reference_stroke_width_px"] == 6
			assert endpoint["gap_reference_stroke_width_source"] == "incident_normal_bonds"
			assert endpoint["signed_gap_strokes"] == 8 / 6
		for bond, width in ((left, 4), (right, 8)):
			for endpoint in bond["endpoints"]:
				assert endpoint["gap_reference_stroke_width_px"] == width
				assert endpoint["gap_reference_stroke_width_source"] == "bond_footprint"


# ============================================
def test_solid_wedge_reference_preserves_tight_detached_and_collision_checks() -> None:
	"""The normal reference still exposes a slight touch, excessive gap and overlap."""
	policy = MeasurementPolicy()
	tight = measure_scene(_solid_wedge_scene(gap=1))
	assert "wedge:a: bond overlaps or touches target label" in violations(tight, policy)

	detached = measure_scene(_solid_wedge_scene(gap=11))
	assert detached["bonds"][1]["endpoints"][0]["signed_gap_glyph_height"] < policy.max_gap_glyph_height
	assert "wedge:a: bond is visibly detached from target character" in violations(detached, policy)

	overlap = measure_scene(_solid_wedge_scene(gap=-1))
	assert "wedge:a: bond collides with target full label" in violations(overlap, policy)


# ============================================
def test_solid_wedge_reference_ignores_disconnected_normal_ink() -> None:
	"""A detached eight-pixel island cannot replace the valid four-pixel reference."""
	scene = _solid_wedge_scene(gap=8)
	left, wedge, right = scene.bonds
	disconnected = numpy.zeros_like(left.footprint_mask)
	disconnected[112:120, 55:75] = True
	decoy = BondLayer("split-normal", "a", "b", "normal", disconnected)
	scene = dataclasses.replace(
		scene,
		bonds=(left, wedge, dataclasses.replace(right, style="bold"), decoy),
	)

	report = measure_scene(scene)
	assert report["bonds"][3]["style_topology"]["style_topology_pass"] is False
	for endpoint in report["bonds"][1]["endpoints"]:
		assert endpoint["gap_reference_stroke_width_px"] == 4
		assert endpoint["gap_reference_stroke_width_source"] == "incident_normal_bonds"


# ============================================
def test_wedge_reference_falls_back_without_valid_normal_neighbors() -> None:
	"""Bold neighbors cannot set gap scale, and a Haworth wedge uses its own ink."""
	scene = _solid_wedge_scene(gap=8)
	left, wedge, right = scene.bonds
	bold_bonds = (dataclasses.replace(left, style="bold"), wedge, dataclasses.replace(right, style="bold"))
	haworth_bonds = (left, dataclasses.replace(wedge, style="haworth-front-wedge"), right)
	policy = MeasurementPolicy()
	for bonds in (bold_bonds, haworth_bonds):
		report = measure_scene(dataclasses.replace(scene, bonds=bonds))
		for endpoint in report["bonds"][1]["endpoints"]:
			assert endpoint["gap_reference_stroke_width_source"] == "bond_footprint"
			assert endpoint["gap_reference_stroke_width_px"] == endpoint["bond_stroke_width_px"]
		assert "wedge:a: bond is visibly detached from target character" in violations(report, policy)


# ============================================
def test_parallel_gap_detects_a_drop_at_fixed_scale() -> None:
	"""Distinguish the tight and corrected diagonal receipts on a 32-pixel cap."""
	scene = _regular_horizontal_scene()
	scene = dataclasses.replace(scene, bonds=(dataclasses.replace(scene.bonds[0], style="double"),))
	report = measure_scene(scene)
	endpoint = report["bonds"][0]["endpoints"][0]
	endpoint["glyph_height_px"] = 32.0
	endpoint["signed_gap_glyph_height"] = 3.95 / 32.0
	assert static_bond_proportion_violations(scene, report) == []
	endpoint["signed_gap_glyph_height"] = 3.27 / 32.0
	assert any("gap is too tight" in item for item in static_bond_proportion_violations(scene, report))


# ============================================
def test_regular_horizontal_profile_uses_alpha_coverage_and_actual_glyph_height() -> None:
	"""The fixed-corpus gate separates ordinary gap and alpha-width regressions."""
	assert _static_violations(_regular_horizontal_scene()) == []
	faded = _regular_horizontal_scene()
	# Six occupied rows, four equivalent opaque rows. Counting nonzero
	# pixels alone would accept the thin stroke.
	samples = (faded.bonds[0].footprint_mask * 170).astype(numpy.uint8)
	faded = dataclasses.replace(faded, bonds=(dataclasses.replace(faded.bonds[0], alpha_coverage=samples),))
	assert any("alpha width is too thin" in failure for failure in _static_violations(faded))
	too_tight = _static_violations(_regular_horizontal_scene(gap=3))
	assert any("gap is too tight" in failure for failure in too_tight)
	too_thin = _static_violations(_regular_horizontal_scene(width=4))
	assert any("alpha width is too thin" in failure for failure in too_thin)
	too_wide = _static_violations(_regular_horizontal_scene(width=8))
	assert any("alpha width is too wide" in failure for failure in too_wide)


# ============================================
def test_regular_horizontal_profile_skips_unfixed_or_nonhorizontal_bonds() -> None:
	"""The corpus gate leaves arbitrary authored and nonhorizontal bonds alone."""
	assert _static_violations(_style_scene("normal", good=True)) == []
	horizontal = _regular_horizontal_scene()
	vertical = dataclasses.replace(
		horizontal,
		composite=numpy.rot90(horizontal.composite),
		atoms={
			atom_id: dataclasses.replace(
				atom,
				core_mask=numpy.rot90(atom.core_mask),
				full_label_mask=numpy.rot90(atom.full_label_mask),
			)
			for atom_id, atom in horizontal.atoms.items()
		},
		bonds=(dataclasses.replace(
			horizontal.bonds[0],
			footprint_mask=numpy.rot90(horizontal.bonds[0].footprint_mask),
			alpha_coverage=numpy.rot90(horizontal.bonds[0].alpha_coverage),
		),),
	)
	assert _static_violations(vertical) == []


# ============================================
def _pad_scene(
	scene: SceneLayers,
	padding: tuple[tuple[int, int], tuple[int, int]],
) -> SceneLayers:
	"""Pad every raster layer consistently for a framing-behavior test."""
	composite = numpy.pad(scene.composite, padding)
	return dataclasses.replace(
		scene,
		composite=composite,
		atoms={
			atom_id: dataclasses.replace(
				atom,
				core_mask=numpy.pad(atom.core_mask, padding),
				full_label_mask=numpy.pad(atom.full_label_mask, padding),
			)
			for atom_id, atom in scene.atoms.items()
		},
		bonds=tuple(
			dataclasses.replace(bond, footprint_mask=numpy.pad(bond.footprint_mask, padding))
			for bond in scene.bonds
		),
		viewport_width_px=composite.shape[1],
		viewport_height_px=composite.shape[0],
	)


# ============================================
def _reverse_footprint_direction(scene: SceneLayers) -> SceneLayers:
	"""Mirror a wedge footprint while retaining its declared source endpoints."""
	bond = scene.bonds[0]
	footprint = numpy.fliplr(bond.footprint_mask)
	composite = footprint.copy()
	for atom in scene.atoms.values():
		composite |= atom.full_label_mask
	return dataclasses.replace(
		scene,
		composite=composite,
		bonds=(
			BondLayer(
				bond.bond_id,
				bond.start_atom,
				bond.end_atom,
				bond.style,
				footprint,
			),
		),
	)


# ============================================
def test_diagonal_wedge_taper_survives_pixel_grid_phase() -> None:
	"""A rotated wedge preserves its taper while a shallow trapezoid fails."""
	start = numpy.array([50.0, 30.0])
	for rise in (0, 19, 80):
		end = start + [rise, 150]
		axis = (end - start) / numpy.linalg.norm(end - start)
		normal = numpy.array([-axis[1], axis[0]])
		tip, base = start + 3.5 * axis, end - 3.5 * axis
		for tip_width, passes in ((4, True), (8, False)):
			points = numpy.array([
				tip + normal * tip_width / 2, base + normal * 11.5,
				base - normal * 11.5, tip - normal * tip_width / 2,
			])
			image = numpy.zeros((180, 210), dtype=numpy.uint8)
			vertices = numpy.rint(points[:, ::-1] * 256).astype(numpy.int32)
			cv2.fillConvexPoly(image, vertices, 255, lineType=cv2.LINE_AA, shift=8)
			bond = BondLayer("wedge", "a", "b", "haworth-front-wedge", image > 8)
			assert _style_topology(bond, start, end)["style_topology_pass"] == passes


# ============================================
def test_wedge_topology_is_independent_of_declared_endpoint_order() -> None:
	"""A wedge may widen toward either source endpoint without becoming invalid."""
	for style in ("solid-wedge", "haworth-front-wedge"):
		reverse = measure_scene(
			_reverse_footprint_direction(_style_scene(style, good=True))
		)
		assert reverse["bonds"][0]["style_topology"]["style_topology_pass"], style


# ============================================
def test_parallel_endpoint_axis_is_not_weighted_by_lane_raster_area() -> None:
	"""A centered double bond remains centered when its lanes rasterize unequally."""
	scene = _style_scene("double", good=True)
	footprint = scene.bonds[0].footprint_mask.copy()
	# Deliberately thicken just the upper lane while preserving both lane
	# centerlines. Pixel-count aggregation would pull the measured attachment
	# off the axis; one median per connected lane must not.
	footprint[40:42, 26:136] = True
	footprint[57:61, 26:136] = True
	altered = dataclasses.replace(
		scene,
		composite=scene.composite | footprint,
		bonds=(dataclasses.replace(scene.bonds[0], footprint_mask=footprint),),
	)
	endpoints = measure_scene(altered)["bonds"][0]["endpoints"]
	assert (
		max(endpoint["perpendicular_error_glyph_height"] for endpoint in endpoints)
		< 0.03
	)


# ============================================
def test_parallel_bond_rejects_a_disjoint_but_visually_touching_label_gap() -> None:
	"""Parallel ink needs visible breathing room in addition to zero collision."""
	scene = _style_scene("double", good=True)
	footprint = numpy.zeros_like(scene.bonds[0].footprint_mask)
	footprint[42:45, 22:138] = True
	footprint[54:57, 22:138] = True
	altered = dataclasses.replace(
		scene,
		composite=scene.atoms["a"].full_label_mask
		| scene.atoms["b"].full_label_mask
		| footprint,
		bonds=(dataclasses.replace(scene.bonds[0], footprint_mask=footprint),),
	)
	report = measure_scene(altered)
	assert all(
		endpoint["own_full_label_collision_pixels"] == 0
		for endpoint in report["bonds"][0]["endpoints"]
	)
	assert any(
		"overlaps or touches target label" in item
		for item in violations(report, MeasurementPolicy())
	)


# ============================================
def test_v2_style_predicates_accept_good_and_reject_deliberately_bad_final_ink() -> None:
	"""Every supported style has a positive and adversarial raster topology oracle."""
	for style in (
		"normal",
		"double",
		"triple",
		"dashed",
		"bold",
		"wavy",
		"solid-wedge",
		"hashed-wedge",
		"haworth-front-stroke",
		"haworth-front-wedge",
	):
		good = measure_scene(_style_scene(style, good=True))["bonds"][0]["style_topology"]
		bad = measure_scene(_style_scene(style, good=False))["bonds"][0]["style_topology"]
		assert good["style_topology_pass"], f"synthetic good {style}: {good}"
		assert not bad["style_topology_pass"], f"synthetic bad {style}: {bad}"


# ============================================
def test_dashed_topology_is_independent_of_fixed_cross_section_phase() -> None:
	"""Separated endpoint-spanning dashes remain valid when fixed samples hit gaps."""
	scene = _style_scene("dashed", good=True)
	footprint = numpy.zeros_like(scene.bonds[0].footprint_mask)
	for left, right in ((26, 36), (46, 55), (65, 74), (84, 93), (103, 116), (126, 136)):
		footprint[48:52, left:right] = True
	altered = dataclasses.replace(
		scene,
		composite=scene.atoms["a"].full_label_mask
		| scene.atoms["b"].full_label_mask
		| footprint,
		bonds=(dataclasses.replace(scene.bonds[0], footprint_mask=footprint),),
	)
	topology = measure_scene(altered)["bonds"][0]["style_topology"]
	assert topology["midpoint_lane_count"] == 0
	assert topology["style_topology_pass"]


# ============================================
def test_haworth_front_forms_reject_each_others_final_ink_topology() -> None:
	"""q1 foreground strokes and w1 foreground wedges are independently classified."""
	stroke_scene = _style_scene("haworth-front-stroke", good=True)
	wedge_scene = _style_scene("haworth-front-wedge", good=True)
	stroke_as_wedge = SceneLayers(
		stroke_scene.schema,
		stroke_scene.composite,
		stroke_scene.atoms,
		(BondLayer("bond", "a", "b", "haworth-front-wedge", stroke_scene.bonds[0].footprint_mask),),
		stroke_scene.pixel_scale,
		stroke_scene.viewport_width_px,
		stroke_scene.viewport_height_px,
	)
	wedge_as_stroke = SceneLayers(
		wedge_scene.schema,
		wedge_scene.composite,
		wedge_scene.atoms,
		(BondLayer("bond", "a", "b", "haworth-front-stroke", wedge_scene.bonds[0].footprint_mask),),
		wedge_scene.pixel_scale,
		wedge_scene.viewport_width_px,
		wedge_scene.viewport_height_px,
	)
	assert not measure_scene(stroke_as_wedge)["bonds"][0]["style_topology"]["style_topology_pass"]
	assert not measure_scene(wedge_as_stroke)["bonds"][0]["style_topology"]["style_topology_pass"]


# ============================================
def test_v2_uses_full_label_masks_for_collision_not_only_core_attachment() -> None:
	"""A bond through a charge/decorative label pixel fails even when the core is clear."""
	scene = _style_scene("normal", good=True)
	shape = scene.composite.shape
	decorated_core = numpy.zeros(shape, dtype=bool)
	decorated_core[40:60, 76:84] = True
	full_label = decorated_core.copy()
	full_label[47:53, 100:108] = True
	atoms = {**scene.atoms, "third": AtomLayer("third", "N", decorated_core, full_label)}
	footprint = scene.bonds[0].footprint_mask.copy()
	footprint[48:52, 100:108] = True
	composite = scene.composite | decorated_core | full_label | footprint
	collision_scene = SceneLayers(
		RASTER_LAYER_MANIFEST_V2_SCHEMA,
		composite,
		atoms,
		(BondLayer("bond", "a", "b", "normal", footprint),),
		1.0,
		shape[1],
		shape[0],
	)
	report = measure_scene(collision_scene)
	endpoint = report["bonds"][0]["endpoints"][0]
	assert endpoint["third_full_label_collision_pixels"] > 0
	assert any("non-endpoint full label" in item for item in violations(report, MeasurementPolicy()))


# ============================================
def test_v2_composition_rejects_unexplained_foreground() -> None:
	"""Composition rejects foreground that no declared layer owns."""
	scene = _style_scene("normal", good=True)
	composite = scene.composite.copy()
	composite[2:12, 2:12] = True
	altered = SceneLayers(
		RASTER_LAYER_MANIFEST_V2_SCHEMA,
		composite,
		scene.atoms,
		scene.bonds,
		scene.pixel_scale,
		scene.viewport_width_px,
		scene.viewport_height_px,
	)
	report = measure_scene(altered)
	assert any("unexplained foreground" in item for item in violations(report, MeasurementPolicy()))


# ============================================
def test_v2_composition_accepts_elongated_and_rejects_tiny_scenes() -> None:
	"""Dominant-axis framing admits long chemistry while rejecting tiny scenes."""
	scene = _style_scene("normal", good=True)
	elongated = _pad_scene(scene, ((200, 200), (0, 0)))
	tiny = _pad_scene(scene, ((950, 950), (950, 950)))
	assert not any(
		"under-framed" in item
		for item in violations(measure_scene(elongated), MeasurementPolicy())
	)
	assert any(
		"under-framed" in item for item in violations(measure_scene(tiny), MeasurementPolicy())
	)


# ============================================
def test_raw_final_ink_profile_omits_viewport_framing_but_keeps_integrity_checks() -> None:
	"""Native diagnostic rasters are geometry evidence, not user-facing framing."""
	scene = _style_scene("normal", good=True)
	from measure_stack.contracts import CaptureProfile
	raw_scene = SceneLayers(
		scene.schema, scene.composite, scene.atoms, scene.bonds, scene.pixel_scale,
		scene.viewport_width_px, scene.viewport_height_px, capture_profile=CaptureProfile(
			"raw_test", (-200.0, -200.0, 400.0, 400.0), 160, 100, 1.0, "raw_final_ink",
		),
	)
	report = measure_scene(raw_scene)
	assert not any(
		"scene occupancy" in item or "under-framed" in item
		for item in violations(report, MeasurementPolicy())
	)
	broken_composite = raw_scene.composite.copy()
	broken_composite[2:12, 2:12] = True
	broken = dataclasses.replace(raw_scene, composite=broken_composite)
	assert any("unexplained foreground" in item for item in violations(measure_scene(broken), MeasurementPolicy()))


def test_nonfinite_measurement_is_a_violation_and_writes_json_null(tmp_path: pathlib.Path) -> None:
	"""Diagnostic JSON preserves a nonfinite failure category without NaN tokens."""
	scene = _style_scene("normal", good=True)
	report = measure_scene(scene)
	endpoint = report["bonds"][0]["endpoints"][0]
	endpoint["perpendicular_error_px"] = math.inf
	endpoint["perpendicular_error_glyph_height"] = math.inf
	report["violations"] = violations(report, MeasurementPolicy())
	assert any("measurement is nonfinite" in item for item in report["violations"])
	output = tmp_path / "nonfinite-output"
	write_diagnostics(scene, report, output)
	saved = json.loads((output / "measurement_report.json").read_text(encoding="utf-8"))
	saved_endpoint = saved["bonds"][0]["endpoints"][0]
	assert (
		saved_endpoint["perpendicular_error_px"],
		saved_endpoint["perpendicular_error_glyph_height"],
	) == (None, None)
