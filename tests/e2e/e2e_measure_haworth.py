"""Rerender Ferrum's Haworth corpus and measure the actual vector ink."""

# Standard Library
import collections
import copy
import json
import math
import pathlib
import subprocess
import sys
import tempfile

# Third-party modules
import cv2
import lxml.etree
import numpy
import resvg_py

# Local modules
import e2e_stereo_depiction as stereo
import e2e_sugar_projections as sugar

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "tests"))

from e2e import stereo_cli

import measure_stack.contracts as contracts
import measure_stack.measure as measure


#============================================
def alpha_layer(group: lxml.etree._Element, profile: contracts.CaptureProfile) -> numpy.ndarray:
	"""Capture a single SVG layer with the same framing and scale as its composite."""
	view_box = " ".join(str(value) for value in profile.source_rect)
	svg = (
		f'<svg xmlns="http://www.w3.org/2000/svg" width="{profile.pixel_width}" '
		f'height="{profile.pixel_height}" viewBox="{view_box}">'
		f'{lxml.etree.tostring(group, encoding="unicode")}</svg>'
	)
	png = resvg_py.svg_to_bytes(svg_string=svg, skip_system_fonts=True)
	image = cv2.imdecode(numpy.frombuffer(png, numpy.uint8), cv2.IMREAD_UNCHANGED)
	return image[:, :, 3].copy()


#============================================
def ring_cycles(atoms: list[lxml.etree._Element], bonds: list[lxml.etree._Element]) -> set[frozenset[str]]:
	"""Find the chemically meaningful C/O cycles without drawing coordinates."""
	atom_by_id = {atom.attrib["id"]: atom for atom in atoms}
	neighbors = {atom_id: set() for atom_id in atom_by_id}
	for bond in bonds:
		start = bond.attrib["start"]
		end = bond.attrib["end"]
		neighbors[start].add(end)
		neighbors[end].add(start)
	cycles: set[frozenset[str]] = set()
	for start in atom_by_id:
		def visit(current: str, path: tuple[str, ...]) -> None:
			for next_atom in neighbors[current]:
				if next_atom == start and len(path) in {5, 6}:
					cycles.add(frozenset(path))
				elif next_atom not in path and len(path) < 6:
					visit(next_atom, (*path, next_atom))
		visit(start, (start,))
	return {
		cycle for cycle in cycles
		if [atom_by_id[atom_id].attrib["name"] for atom_id in cycle].count("O") == 1
		and {atom_by_id[atom_id].attrib["name"] for atom_id in cycle} <= {"C", "O"}
	}


#============================================
def check_glycogen_fragment(document: pathlib.Path) -> None:
	"""Verify two alpha(1-4) glucose trimers with an alpha(1-6) branch."""
	root = stereo.xml(document.read_text(encoding="utf-8"), document.name)
	atoms = root.findall(".//{*}atom")
	bonds = root.findall(".//{*}bond")
	atom_by_id = {atom.attrib["id"]: atom for atom in atoms}
	names = {atom_id: atom.attrib["name"] for atom_id, atom in atom_by_id.items()}
	neighbors = {atom_id: set() for atom_id in atom_by_id}
	for bond in bonds:
		start = bond.attrib["start"]
		end = bond.attrib["end"]
		neighbors[start].add(end)
		neighbors[end].add(start)
	coordinates = {
		atom_id: tuple(
			stereo.coordinate_points(atom.find("{*}point").attrib[axis])
			for axis in ("x", "y")
		)
		for atom_id, atom in atom_by_id.items()
	}
	cycles = ring_cycles(atoms, bonds)
	if len(cycles) != 6 or any(len(cycle) != 6 for cycle in cycles):
		raise ValueError("glycogen fragment needs six glucopyranose rings")
	residues = {}
	positions = {}
	for cycle in cycles:
		ring_oxygen, = (atom_id for atom_id in cycle if names[atom_id] == "O")
		anomeric_carbon = max(neighbors[ring_oxygen] & cycle, key=lambda atom_id: coordinates[atom_id][0])
		residue_id = anomeric_carbon
		previous = ring_oxygen
		carbon = anomeric_carbon
		attachments = {}
		for position, expected_down in enumerate((True, True, False, True, False), start=1):
			ligands = neighbors[carbon] - cycle
			if len(ligands) != 1:
				raise ValueError(f"glycogen C{position} needs one external ligand")
			ligand, = ligands
			expected_element = "C" if position == 5 else "O"
			if names[ligand] != expected_element:
				raise ValueError(f"glycogen C{position} needs an external {expected_element}")
			delta = coordinates[ligand][1] - coordinates[carbon][1]
			if delta == 0 or (delta > 0) != expected_down:
				raise ValueError(f"glycogen C{position} loses its alpha-D-glucose face")
			positions[carbon] = (residue_id, position)
			attachments[position] = ligand
			following = (neighbors[carbon] & cycle) - {previous}
			if len(following) != 1:
				raise ValueError(f"glycogen C{position} does not continue around one ring")
			previous, carbon = carbon, following.pop()
		if carbon != ring_oxygen:
			raise ValueError("glycogen glucose ring does not close at its oxygen")
		positions[attachments[5]] = (residue_id, 6)
		residues[residue_id] = attachments
	if len(positions) != 36:
		raise ValueError("glycogen fragment needs six complete glucose residue maps")
	links = []
	for residue_id, attachments in residues.items():
		bridge = attachments[1]
		if len(neighbors[bridge]) == 1:
			continue
		if len(neighbors[bridge]) != 2:
			raise ValueError("glycogen anomeric oxygen has an invalid valence")
		acceptor, = neighbors[bridge] - {residue_id}
		if acceptor not in positions or positions[acceptor][1] not in {4, 6}:
			raise ValueError("glycogen link must terminate at glucose C4 or C6")
		links.append((residue_id, *positions[acceptor]))
	if len(links) != 5:
		raise ValueError("glycogen fragment needs five glycosidic links")
	c4_links = [(source, target) for source, target, position in links if position == 4]
	c6_links = [(source, target) for source, target, position in links if position == 6]
	if len(c4_links) != 4 or len(c6_links) != 1:
		raise ValueError("glycogen fragment needs four alpha(1-4) and one alpha(1-6) links")
	c4_sources = {source for source, _ in c4_links}
	c4_targets = {target for _, target in c4_links}
	chain_leaves = c4_targets - c4_sources
	chain_internal = c4_sources & c4_targets
	branch_source, branch_target = c6_links[0]
	if len(c4_sources - c4_targets) != 2 or len(chain_leaves) != 2 or len(chain_internal) != 2:
		raise ValueError("glycogen alpha(1-4) links do not form two maltotriose chains")
	if {target for source, target in c4_links if source in chain_internal} != chain_leaves:
		raise ValueError("each maltotriose needs exactly one internal glucose")
	if branch_source not in chain_leaves or branch_target not in chain_internal:
		raise ValueError("glycogen alpha(1-6) branch misses its chain leaf or middle glucose")
	if (branch_target, branch_source) in c4_links:
		raise ValueError("glycogen branch must join the two different chains")
	linked_sources = {source for source, _, _ in links}
	free_anomers = set(residues) - linked_sources
	if free_anomers != chain_leaves - {branch_source}:
		raise ValueError("glycogen fragment needs one free alpha reducing end")


#============================================
def ring_carbons(atoms: list[lxml.etree._Element], bonds: list[lxml.etree._Element]) -> set[str]:
	"""Return carbon vertices in five- or six-membered C/O ring cycles."""
	atom_by_id = {atom.attrib["id"]: atom for atom in atoms}
	carbons = set()
	for cycle in ring_cycles(atoms, bonds):
		carbons.update(
			atom_id for atom_id in cycle if atom_by_id[atom_id].attrib["name"] == "C"
		)
	return carbons


#============================================
def implicit_haworth_carbons(
	atoms: list[lxml.etree._Element], bonds: list[lxml.etree._Element],
) -> set[str]:
	"""Return skeletal ring carbons and the directed side-chain stereo centers."""
	atom_by_id = {atom.attrib["id"]: atom for atom in atoms}
	implicit = ring_carbons(atoms, bonds)
	for bond in bonds:
		if bond.attrib["type"] in {"h1", "w1"} and atom_by_id[bond.attrib["start"]].attrib["name"] == "C":
			implicit.add(bond.attrib["start"])
	return implicit


#============================================
def condensed_ch2oh_bonds(
	atoms: list[lxml.etree._Element], bonds: list[lxml.etree._Element], ring_carbon_ids: set[str],
) -> set[int]:
	"""Identify the deliberate label-to-label C--O omission in condensed CH2OH."""
	atom_by_id = {atom.attrib["id"]: atom for atom in atoms}
	degrees = collections.Counter(bond.attrib[end] for bond in bonds for end in ("start", "end"))
	result = set()
	for index, bond in enumerate(bonds):
		if bond.attrib.get("condensed") != "hydroxymethyl":
			continue
		first = atom_by_id[bond.attrib["start"]]
		second = atom_by_id[bond.attrib["end"]]
		carbon, oxygen = (first, second) if first.attrib["name"] == "C" else (second, first)
		if {
			first.attrib["name"], second.attrib["name"],
		} == {"C", "O"} and oxygen.attrib["id"] not in ring_carbon_ids:
			if degrees[oxygen.attrib["id"]] == 1 and degrees[carbon.attrib["id"]] == 2:
				result.add(index)
	return result


#============================================
def ink_gap(first: numpy.ndarray, second: numpy.ndarray) -> float:
	"""Measure horizontal blank columns between two label ink runs."""
	first_columns = numpy.where(first)[1]
	second_columns = numpy.where(second)[1]
	if first_columns.max() < second_columns.min():
		return float(second_columns.min() - first_columns.max() - 1)
	if second_columns.max() < first_columns.min():
		return float(first_columns.min() - second_columns.max() - 1)
	return 0.0


#============================================
def intra_label_gap(pieces: list[numpy.ndarray]) -> float:
	"""Return the largest left-to-right adjacent glyph interval in one abbreviation."""
	ordered = sorted(pieces, key=lambda mask: int(numpy.where(mask)[1].min()))
	gaps = [ink_gap(first, second) for first, second in zip(ordered, ordered[1:])]
	return max(gaps) if gaps else 0.0


#============================================
def haworth_cdml(ferrum: pathlib.Path, smiles: str, destination: pathlib.Path) -> pathlib.Path:
	"""Publish the Haworth-owned CDML so the audit reads its actual ring geometry."""
	result = subprocess.run(
		[str(ferrum), "haworth", "--cdml", smiles, "-o", str(destination)],
		text=True,
		stdout=subprocess.PIPE,
		stderr=subprocess.PIPE,
		check=False,
	)
	if result.returncode != 0 or result.stdout or result.stderr or not destination.is_file():
		raise ValueError(f"haworth --cdml did not publish {destination.name}: {result.stderr.strip()}")
	return destination


#============================================
def capture(svg: pathlib.Path, document: pathlib.Path) -> tuple[contracts.SceneLayers, dict]:
	"""Obtain identities from CDML and isolate the published SVG drawing operations."""
	graph = stereo.xml(document.read_text(encoding="utf-8"), document.name)
	atoms = graph.findall(".//{*}atom")
	bonds = graph.findall(".//{*}bond")
	root = stereo.xml(svg.read_text(encoding="utf-8"), svg.name)
	if root.findall(".//{*}image") or root.findall(".//{*}text") or len(root) != 1:
		raise ValueError(f"{svg.name} requires one vector molecule")
	# Per-drawing bounds keep large oligosaccharides precise without giant rasters.
	points = [
		(
			stereo.coordinate_points(atom.find("{*}point").attrib["x"]),
			stereo.coordinate_points(atom.find("{*}point").attrib["y"]),
		)
		for atom in atoms
	]
	padding = 42.0
	minimum_x = min(point[0] for point in points) - padding
	minimum_y = min(point[1] for point in points) - padding
	maximum_x = max(point[0] for point in points) + padding
	maximum_y = max(point[1] for point in points) + padding
	rect = (
		math.floor(minimum_x), math.floor(minimum_y),
		math.ceil(maximum_x - minimum_x), math.ceil(maximum_y - minimum_y),
	)
	profile = contracts.CaptureProfile("haworth", rect, rect[2] * 4, rect[3] * 4, 4, "diagnostic")
	groups = {int(group.attrib["data-ferrum-source-order"]): group for group in root[0]}
	ring_carbon_ids = implicit_haworth_carbons(atoms, bonds)
	hidden = {atom.attrib["id"] for atom in atoms if atom.attrib.get("show") == "no"}
	if hidden != ring_carbon_ids:
		raise ValueError(f"{svg.name} must hide only its skeletal carbon junctions")
	visible_atom_orders = {
		index for index, atom in enumerate(atoms) if atom.attrib["id"] not in ring_carbon_ids
	}
	condensed_bonds = condensed_ch2oh_bonds(atoms, bonds, ring_carbon_ids)
	bond_orders = {
		len(atoms) + index for index in range(len(bonds)) if index not in condensed_bonds
	}
	if len(groups) != len(root[0]) or set(groups) != visible_atom_orders | bond_orders:
		raise ValueError(
			f"{svg.name} must omit only ring-carbon labels and condensed CH2OH C--O ink"
		)
	degrees = collections.Counter(bond.attrib[end] for bond in bonds for end in ("start", "end"))
	ring_atoms = set().union(*ring_cycles(atoms, bonds))
	labels = {}
	label_pieces = {}
	capture_violations = []
	for index, atom in enumerate(atoms):
		if index not in visible_atom_orders:
			continue
		group = groups[index]
		atom_id = atom.attrib["id"]
		# Terminal oxygens need O and H outlines. Bridging oxygens need only O.
		if atom.attrib["name"] == "O" and len(group[0]) != {1: 2, 2: 1}[degrees[atom_id]]:
			raise ValueError(f"{svg.name} has incorrect hydroxyl ink at {atom_id}")
		if atom.attrib["name"] == "O":
			expected = "#8b0000" if atom_id in ring_atoms else "#000000"
			if group[0].attrib.get("fill", "").lower() != expected:
				capture_violations.append(f"{svg.name} oxygen {atom_id} needs {expected} ink")
		# The first outline is the elemental core, even for a left-facing HO.
		core = copy.deepcopy(group)
		del core[0][1:]
		labels[atom_id] = contracts.AtomLayer(
			atom_id, atom.attrib["name"], alpha_layer(core, profile) != 0, alpha_layer(group, profile) != 0,
		)
		pieces = []
		for path_index in range(len(group[0])):
			piece = copy.deepcopy(group)
			for child_index, child in enumerate(list(piece[0])):
				if child_index != path_index:
					piece[0].remove(child)
			mask = alpha_layer(piece, profile) != 0
			if mask.any():
				pieces.append(mask)
		label_pieces[atom_id] = pieces
	for index in condensed_bonds:
		bond = bonds[index]
		first = labels[bond.attrib["start"]]
		second = labels[bond.attrib["end"]]
		gap = ink_gap(first.full_label_mask, second.full_label_mask)
		oxygen_id = next(
			atom_id for atom_id in (bond.attrib["start"], bond.attrib["end"])
			if next(atom for atom in atoms if atom.attrib["id"] == atom_id).attrib["name"] == "O"
		)
		intra_gap = intra_label_gap(label_pieces[oxygen_id])
		if abs(gap - intra_gap) > 1.0:
			capture_violations.append(
				f"{svg.name} condensed CH2OH gap {gap:.0f}px differs from O--H {intra_gap:.0f}px"
			)
	strokes = []
	all_strokes = []
	for index, bond in enumerate(bonds, start=len(atoms)):
		if index - len(atoms) in condensed_bonds:
			continue
		group = groups[index]
		if len(group) != 1 and bond.attrib["type"] != "h1":
			raise ValueError(f"{svg.name} requires one stroke per single bond")
		if bond.attrib["type"] in {"n1", "q1"} and group[0].attrib.get("stroke-linecap") != "round":
			capture_violations.append(f"{svg.name} bond {bond.attrib['id']} lost its round caps")
		style = "normal"
		if bond.attrib["type"] == "w1" and bond.attrib.get("haworth_position") == "front":
			style = "haworth-front-wedge"
		elif bond.attrib["type"] == "q1" and bond.attrib.get("haworth_position") == "front":
			style = "haworth-front-stroke"
		elif bond.attrib["type"] == "h1":
			style = "hashed-wedge"
		elif bond.attrib["type"] == "w1":
			style = "solid-wedge"
		alpha = alpha_layer(group, profile)
		stroke = contracts.BondLayer(
			bond.attrib["id"], bond.attrib["start"], bond.attrib["end"], style, alpha != 0, alpha,
		)
		all_strokes.append(stroke)
		if bond.attrib["start"] in labels and bond.attrib["end"] in labels:
			strokes.append(stroke)
	composite = alpha_layer(root[0], profile) != 0
	if composite[[0, -1], :].any() or composite[:, [0, -1]].any():
		raise ValueError(f"{svg.name} crosses the capture window")
	# A wider diagnostic capture exposes any ink cut off by the actual SVG viewport.
	left, top, width, height = map(float, root.attrib["viewBox"].split())
	rows, cols = numpy.nonzero(composite)
	x0, y0 = rect[:2]
	if (
		cols.min() < math.floor((left - x0) * 4) or cols.max() >= math.ceil((left + width - x0) * 4)
		or rows.min() < math.floor((top - y0) * 4) or rows.max() >= math.ceil((top + height - y0) * 4)
	):
		capture_violations.append(f"{svg.name} has ink outside its SVG viewBox")
	audit_composite = numpy.zeros_like(composite)
	for atom_id, atom in labels.items():
		if numpy.any(audit_composite & atom.full_label_mask):
			capture_violations.append(f"{svg.name} label {atom_id} overlaps another label")
		audit_composite |= atom.full_label_mask
	for stroke in all_strokes:
		audit_composite |= stroke.footprint_mask
	if numpy.any(composite & ~audit_composite) or numpy.any(audit_composite & ~composite):
		raise ValueError(f"{svg.name} composite ink differs from its declared vector layers")
	scene_composite = numpy.zeros_like(composite)
	for atom in labels.values():
		scene_composite |= atom.full_label_mask
	for stroke in strokes:
		scene_composite |= stroke.footprint_mask
	scene = contracts.SceneLayers(
		"ferrum-haworth-ink-v2", scene_composite, labels, tuple(strokes), 4,
		profile.pixel_width, profile.pixel_height, capture_profile=profile,
	)
	return scene, {
		"all_strokes": all_strokes,
		"atoms": atoms,
		"bonds": bonds,
		"profile": profile,
		"ring_carbons": ring_carbon_ids,
		"capture_violations": capture_violations,
		"groups": groups,
	}


#============================================
def raster_point(atom: lxml.etree._Element, profile: contracts.CaptureProfile) -> numpy.ndarray:
	"""Map a CDML coordinate into the fixed audit raster."""
	point = atom.find("{*}point")
	return numpy.array((
		(stereo.coordinate_points(point.attrib["y"]) - profile.source_rect[1]) * profile.device_pixel_ratio,
		(stereo.coordinate_points(point.attrib["x"]) - profile.source_rect[0]) * profile.device_pixel_ratio,
	))


#============================================
def shoulder_profile(mask: numpy.ndarray, profile: contracts.CaptureProfile) -> contracts.CaptureProfile:
	"""Sample the isolated shoulder at 16x within its 4x footprint and a one-unit margin."""
	rows, cols = numpy.nonzero(mask)
	scale = profile.device_pixel_ratio
	x, y = profile.source_rect[:2]
	left = math.floor(x + cols.min() / scale) - 1
	top = math.floor(y + rows.min() / scale) - 1
	width = math.ceil(x + (cols.max() + 1) / scale) + 1 - left
	height = math.ceil(y + (rows.max() + 1) / scale) + 1 - top
	return contracts.CaptureProfile(
		"haworth-shoulder", (left, top, width, height), width * 16, height * 16, 16, "diagnostic",
	)


#============================================
def haworth_front_receipt(facts: dict) -> tuple[list[str], list[dict]]:
	"""Verify the q/w front silhouette without inventing glyphs for bare carbon."""
	atoms = facts["atoms"]
	bonds = facts["bonds"]
	atom_by_id = {atom.attrib["id"]: atom for atom in atoms}
	stroke_by_id = {stroke.bond_id: stroke for stroke in facts["all_strokes"]}
	failures = []
	receipts = []
	for cycle in sorted(ring_cycles(atoms, bonds), key=sorted):
		ring_bonds = [
			bond for bond in bonds
			if {bond.attrib["start"], bond.attrib["end"]} <= cycle
		]
		front_stroke = [
			bond for bond in ring_bonds
			if bond.attrib["type"] == "q1" and bond.attrib.get("haworth_position") == "front"
		]
		shoulders = [
			bond for bond in ring_bonds
			if bond.attrib["type"] == "w1" and bond.attrib.get("haworth_position") == "front"
		]
		back = [bond for bond in ring_bonds if bond not in [*front_stroke, *shoulders]]
		if len(front_stroke) != 1 or len(shoulders) != 2:
			failures.append("each Haworth ring needs one q1 front and two w1 shoulders")
			continue
		q = front_stroke[0]
		q_endpoints = {q.attrib["start"], q.attrib["end"]}
		if any(atom_by_id[atom_id].attrib["name"] != "C" for atom_id in q_endpoints):
			failures.append(f"{q.attrib['id']} front face must join two skeletal carbons")
		if any(
			shoulder.attrib["end"] not in q_endpoints or shoulder.attrib["start"] in q_endpoints
			for shoulder in shoulders
		):
			failures.append(f"{q.attrib['id']} shoulders must taper inward toward its endpoints")
		if {shoulder.attrib["end"] for shoulder in shoulders} != q_endpoints:
			failures.append(f"{q.attrib['id']} needs one shoulder at each front endpoint")
		if any(
			bond.attrib["type"] != "n1" or bond.attrib.get("haworth_position") != "back"
			for bond in back
		):
			failures.append(f"{q.attrib['id']} nonfront ring edges must remain n1/back")
		q_stroke = stroke_by_id.get(q.attrib["id"])
		shoulder_strokes = [stroke_by_id.get(bond.attrib["id"]) for bond in shoulders]
		if q_stroke is None or any(stroke is None for stroke in shoulder_strokes):
			failures.append(f"{q.attrib['id']} front ink is missing")
			continue
		q_start = raster_point(atom_by_id[q.attrib["start"]], facts["profile"])
		q_end = raster_point(atom_by_id[q.attrib["end"]], facts["profile"])
		if abs(q_start[0] - q_end[0]) > 1.0:
			failures.append(f"{q.attrib['id']} front stroke is not horizontal")
		front_mask = q_stroke.footprint_mask.copy()
		style_rows = [measure._style_topology(q_stroke, q_start, q_end)]
		for shoulder, stroke in zip(shoulders, shoulder_strokes, strict=True):
			front_mask |= stroke.footprint_mask
			source_order = len(atoms) + bonds.index(shoulder)
			group = facts["groups"][source_order]
			fine_profile = shoulder_profile(stroke.footprint_mask, facts["profile"])
			fine_alpha = alpha_layer(group, fine_profile)
			fine_stroke = contracts.BondLayer(
				stroke.bond_id, stroke.start_atom, stroke.end_atom, stroke.style,
				fine_alpha != 0, fine_alpha,
			)
			fine_start = raster_point(atom_by_id[shoulder.attrib["start"]], fine_profile)
			fine_end = raster_point(atom_by_id[shoulder.attrib["end"]], fine_profile)
			style = measure._style_topology(fine_stroke, fine_start, fine_end)
			if style["terminal_b_cross_section_px"] <= style["terminal_a_cross_section_px"]:
				style["style_topology_pass"] = False
			style_rows.append(style)
		if cv2.connectedComponents(front_mask.astype(numpy.uint8), connectivity=8)[0] != 2:
			failures.append(f"{q.attrib['id']} front face has a seam")
		if not all(row["style_topology_pass"] for row in style_rows):
			failures.append(f"{q.attrib['id']} front stroke or wedge lost its intended taper")
		receipts.append({
			"ring_atoms": sorted(cycle),
			"front_bond": q.attrib["id"],
			"shoulder_bonds": [bond.attrib["id"] for bond in shoulders],
			"style_topology": style_rows,
			"center_samples_per_point": facts["profile"].device_pixel_ratio,
			"shoulder_samples_per_point": fine_profile.device_pixel_ratio,
		})
	return failures, receipts


#============================================
def glyph_endpoint_receipt(scene: contracts.SceneLayers, facts: dict) -> tuple[list[str], list[dict]]:
	"""Keep a strict final-ink gap for each actual glyph, even beside bare carbon."""
	failures = []
	receipts = []
	atom_by_id = {atom.attrib["id"]: atom for atom in facts["atoms"]}
	for bond in facts["all_strokes"]:
		for atom_id in (bond.start_atom, bond.end_atom):
			atom = scene.atoms.get(atom_id)
			if atom is None:
				continue
			other_id = bond.end_atom if atom_id == bond.start_atom else bond.start_atom
			if other_id in scene.atoms:
				continue
			target = measure._center(atom.core_mask, atom_id)
			other = raster_point(atom_by_id[other_id], facts["profile"])
			gap, perpendicular, core_overlap, full_overlap = measure._endpoint_metrics(
				bond.footprint_mask, atom.core_mask, atom.full_label_mask, target, other, False,
			)
			height = float(numpy.ptp(numpy.where(atom.core_mask)[0]) + 1)
			ratio = gap / height
			center_error = perpendicular / height
			receipts.append({
				"bond": bond.bond_id,
				"glyph": atom_id,
				"gap_cap_heights": ratio,
				"center_error_cap_heights": center_error,
				"core_overlap_pixels": core_overlap,
				"full_overlap_pixels": full_overlap,
			})
			policy = measure.MeasurementPolicy()
			minimum = policy.min_gap_strokes * measure._stroke_width(bond.footprint_mask)
			gap_ok = gap >= minimum and ratio <= policy.max_gap_glyph_height
			if bond.style == "normal" and min(abs(target - other)) <= 1.0:
				low, high = measure._STATIC_GAP_GLYPH_HEIGHT
				gap_ok &= low * height - 0.5 <= gap <= high * height + 0.5
			if not gap_ok or center_error > policy.max_perpendicular_glyph_height or full_overlap:
				failures.append(f"bond {bond.bond_id} loses strict glyph alignment at {atom_id}")
	return failures, receipts


#============================================
def bare_junction_receipt(facts: dict) -> tuple[list[str], list[dict]]:
	"""Require continuous final ink at each skeletal ring-carbon junction."""
	failures = []
	receipts = []
	strokes = facts["all_strokes"]
	for atom_id in sorted(facts["ring_carbons"]):
		incident = [
			stroke for stroke in strokes
			if atom_id in {stroke.start_atom, stroke.end_atom} and stroke.style != "hashed-wedge"
		]
		if len(incident) < 2:
			continue
		mask = numpy.zeros_like(incident[0].footprint_mask)
		for stroke in incident:
			mask |= stroke.footprint_mask
		components = cv2.connectedComponents(mask.astype(numpy.uint8), connectivity=8)[0] - 1
		receipts.append({"bare_carbon": atom_id, "components": components})
		if components != 1:
			failures.append(f"skeletal carbon {atom_id} has a broken bond junction")
	return failures, receipts


#============================================
def label_size_receipt(scene: contracts.SceneLayers, facts: dict) -> tuple[list[str], list[dict]]:
	"""Compare each terminal label with the full-sized O on its own ring."""
	atoms = {atom.attrib["id"]: atom for atom in facts["atoms"]}
	points = {key: raster_point(atom, facts["profile"]) for key, atom in atoms.items()}
	heights = {key: int(numpy.ptp(numpy.where(layer.core_mask)[0])) + 1 for key, layer in scene.atoms.items()}
	neighbours = collections.defaultdict(set)
	condensed = {}
	for bond in facts["bonds"]:
		a, b = bond.attrib["start"], bond.attrib["end"]
		neighbours[a].add(b)
		neighbours[b].add(a)
		if bond.attrib.get("condensed") == "hydroxymethyl":
			carbon, oxygen = (a, b) if atoms[a].attrib["name"] == "C" else (b, a)
			condensed[carbon] = oxygen
	receipts = []
	errors = []
	for ring in sorted(ring_cycles(facts["atoms"], facts["bonds"]), key=sorted):
		ring_oxygen, = (key for key in ring if atoms[key].attrib["name"] == "O")
		polygon = cv2.convexHull(numpy.float32([points[key] for key in ring]))
		arms = set().union(*(neighbours[key] - ring for key in ring))
		# Include the two visible terminal groups beyond a CHOH junction. The
		# junction itself is a bare carbon and has no glyph to measure.
		junctions = {
			key for key in arms if atoms[key].attrib["name"] == "C"
			and neighbours[key].intersection(condensed)
		}
		candidates = arms.union(*(neighbours[key] - ring for key in junctions))
		roots = {key for key in candidates if key in condensed or (key in heights and len(neighbours[key]) == 1)}
		inside = {
			key for key in roots | junctions if cv2.pointPolygonTest(polygon, tuple(points[key]), False) > 0
		}
		interior_scale = 0.75 if junctions & inside else (0.9 if len(inside) >= 2 else 1.0)
		for key in sorted(roots):
			scale = interior_scale if key in inside else 1.0
			for glyph in ([key, condensed[key]] if key in condensed else [key]):
				receipts.append({
					"glyph": glyph, "inside": key in inside, "expected_scale": scale,
					"core_height_px": heights[glyph], "reference_height_px": heights[ring_oxygen],
				})
				# Each measured outline can gain one sample from fractional positioning.
				if abs(heights[glyph] - scale * heights[ring_oxygen]) > 2:
					errors.append(f"{glyph} has incorrect label size relative to {ring_oxygen}")
	return errors, receipts


#============================================
def ordinary_stroke_receipt(scene: contracts.SceneLayers, facts: dict) -> tuple[list[str], list[dict]]:
	"""Integrate the actual alpha across the middle of each ordinary stroke."""
	atom_by_id = {atom.attrib["id"]: atom for atom in facts["atoms"]}
	# Stroke weight follows the full-size ring oxygen. A majority of compact
	# interior labels can change the median glyph height without changing a bond.
	ring_atoms = set().union(*ring_cycles(facts["atoms"], facts["bonds"]))
	heights = [
		numpy.ptp(numpy.where(scene.atoms[key].core_mask)[0]) + 1
		for key in ring_atoms if atom_by_id[key].attrib["name"] == "O"
	]
	cap_height = float(numpy.median(heights))
	low, high = measure._REGULAR_HORIZONTAL_WIDTH_GLYPH_HEIGHT
	failures = []
	receipts = []
	for stroke in facts["all_strokes"]:
		if stroke.style != "normal":
			continue
		start = raster_point(atom_by_id[stroke.start_atom], facts["profile"])
		end = raster_point(atom_by_id[stroke.end_atom], facts["profile"])
		coverage = stroke.alpha_coverage
		# Integrate along the shorter dimension and project onto the stroke normal.
		if abs(end[0] - start[0]) > abs(end[1] - start[1]):
			coverage, start, end = coverage.T, start[::-1], end[::-1]
		projection = abs(end[1] - start[1]) / math.dist(start, end)
		width = float(measure._horizontal_width(coverage, start, end) * projection)
		ratio = width / cap_height
		receipts.append({"bond": stroke.bond_id, "stroke_width_px": width, "width_cap_heights": ratio})
		if not low <= ratio <= high:
			failures.append(f"ordinary bond {stroke.bond_id} measures {ratio:.3f} cap heights wide")
	return failures, receipts


#============================================
def inspect_ink(svg: pathlib.Path, document: pathlib.Path) -> dict:
	"""Check final labels, bond topology, attachment, and noncrossing strokes."""
	scene, facts = capture(svg, document)
	report = measure.measure_scene(scene)
	failures = list(facts["capture_violations"])
	failures.extend(measure.violations(report, measure.MeasurementPolicy()))
	failures.extend(measure.static_bond_proportion_violations(scene, report))
	front_failures, front_receipts = haworth_front_receipt(facts)
	failures.extend(front_failures)
	endpoint_failures, endpoint_receipts = glyph_endpoint_receipt(scene, facts)
	failures.extend(endpoint_failures)
	junction_failures, junction_receipts = bare_junction_receipt(facts)
	failures.extend(junction_failures)
	size_failures, size_receipts = label_size_receipt(scene, facts)
	failures.extend(size_failures)
	weight_failures, weight_receipts = ordinary_stroke_receipt(scene, facts)
	failures.extend(weight_failures)
	for index, bond in enumerate(facts["all_strokes"]):
		for other in facts["all_strokes"][index + 1:]:
			if {bond.start_atom, bond.end_atom} & {other.start_atom, other.end_atom}:
				continue
			if numpy.any(bond.footprint_mask & other.footprint_mask):
				failures.append(f"crossing strokes {bond.bond_id} and {other.bond_id}")
	for bond in facts["all_strokes"]:
		for atom_id, atom in scene.atoms.items():
			if atom_id not in {bond.start_atom, bond.end_atom} and numpy.any(
				bond.footprint_mask & atom.full_label_mask
			):
				failures.append(f"bond {bond.bond_id} collides with glyph {atom_id}")
	status = failures or "passed"
	print(f"{svg.name} {len(facts['all_strokes'])} drawn bonds {status}", flush=True)
	return {
		"schema": "ferrum-haworth-ink-receipt-v2",
		"image": str(svg.relative_to(ROOT)),
		"counts": {
			"source_atoms": len(facts["atoms"]),
			"visible_glyphs": len(scene.atoms),
			"skeletal_carbons": len(facts["ring_carbons"]),
			"source_bonds": len(facts["bonds"]),
			"drawn_bonds": len(facts["all_strokes"]),
		},
		"front_faces": front_receipts,
		"glyph_endpoints": endpoint_receipts,
		"bare_junctions": junction_receipts,
		"ordinary_stroke_weights": weight_receipts,
		"terminal_label_sizes": size_receipts,
		"violations": sorted(set(failures)),
		"report": report,
	}


#============================================
def check_glucose_exports(ferrum: pathlib.Path, catalog: pathlib.Path, temp: pathlib.Path) -> None:
	"""Both editable routes must retain each anomer on chemical export."""
	for ring, anomer, source in (
		("pyranose", "alpha", sugar.ALPHA_GLUCOSE),
		("pyranose", "beta", sugar.BETA_GLUCOSE),
		("furanose", "alpha", "O[C@@H]1[C@H](O)[C@@H](O)[C@H](O1)[C@H](O)CO"),
		("furanose", "beta", "O[C@H]1[C@H](O)[C@@H](O)[C@H](O1)[C@H](O)CO"),
	):
		expected = stereo_cli.run(
			ferrum, "convert", "-", "--from", "smiles", "--to", "inchi_standard", "-o", "-", source=source,
		).strip()
		document = temp / f"{anomer}_{ring}_code.cdml"
		stereo_cli.run(
			ferrum, "haworth", "--sugar-code", "ARLRDM", "--ring", ring,
			"--anomer", anomer, "--cdml", "-o", str(document),
		)
		stereo_cli.check_exports(ferrum, document, expected)
		stereo_cli.check_exports(ferrum, catalog / f"{anomer}_d_gluco{ring}.cdml", expected)


#============================================
def main() -> int:
	"""Run public CLI workflows and keep SVGs and measurement receipts in output."""
	ferrum = sugar.parse_args().ferrum.resolve()
	output = ROOT / "output/haworth"
	receipt = output / "measurements.json"
	graph = output / "graph"
	catalog = output / "catalog"
	for directory in (graph, catalog):
		directory.mkdir(parents=True, exist_ok=True)
	# A failed conversion must never leave a previous passing report beside new SVGs.
	receipt.unlink(missing_ok=True)
	# The CLI publishes to new paths only. Keep the previous SVGs intact
	# until every new projection has passed the public structure checks.
	with tempfile.TemporaryDirectory(dir=graph) as staging:
		sugar.check_haworth(ferrum, pathlib.Path(staging))
		for svg in pathlib.Path(staging).glob("*.svg"):
			svg.replace(graph / svg.name)
	stereo.check_glucose_catalog(ferrum, catalog)
	results = []
	for ring in ("glucopyranose", "glucofuranose"):
		for anomer in ("alpha", "beta"):
			svg = catalog / f"{anomer}_d_{ring}.svg"
			results.append(inspect_ink(svg, svg.with_suffix(".cdml")))
	with tempfile.TemporaryDirectory() as temporary:
		check_glucose_exports(ferrum, catalog, pathlib.Path(temporary).resolve())
		for name, smiles, _, _ in sugar.haworth_cases():
			document = haworth_cdml(
				ferrum, smiles, pathlib.Path(temporary).resolve() / f"{name}.cdml",
			)
			if name == "glycogen_fragment":
				check_glycogen_fragment(document)
			results.append(inspect_ink(graph / f"{name}.svg", document))
		receipt.write_text(json.dumps({
			"schema": "ferrum-haworth-ink-measurements-v2",
			"description": {
				"counts": "source, visible glyph, skeletal carbon, and drawn-bond totals",
				"front_faces": "q1 front strokes and their paired inward w1 shoulders",
				"glyph_endpoints": "final-ink gaps for real atom glyph endpoints only",
				"report": "measure-stack label and bond measurements",
			},
			"drawings": results,
		}, indent=2, allow_nan=False) + "\n", encoding="utf-8")
	return int(any(row["violations"] for row in results))


if __name__ == "__main__":
	raise SystemExit(main())
