#!/usr/bin/env python3
"""Render the ten glycolysis loops and measure decoded WebP against Ferrum's SVG frames."""

# Standard Library
import sys
import json
import shutil
import pathlib
import tempfile
import subprocess

# Third-party modules
import cv2
import numpy
import rdkit.Chem

# Local modules
import glycolysis_labels


PADDING_PX = 12


#============================================
def crop_loop(source: pathlib.Path, target: pathlib.Path, capture: pathlib.Path) -> None:
	"""Use one padded rectangle for every displayed frame, including transient accents."""
	ok, animation = cv2.imreadanimation(str(source))
	if not ok or not animation.frames:
		raise ValueError(f"Cannot decode {source.name}")
	frames = animation.frames
	background = animation.bgcolor
	# Work on composited frames, since WebP can encode only the changed pixels.
	used = numpy.zeros(frames[0].shape[:2], dtype=numpy.uint8)
	for frame in frames:
		used |= cv2.bitwise_not(cv2.inRange(frame, background, background))
	x, y, width, height = cv2.boundingRect(used)
	if not width or not height:
		raise ValueError(f"Empty glycolysis animation: {source.name}")

	captions = glycolysis_labels.captions(capture, width, animation.durations)

	def labeled(frame: numpy.ndarray, index: int) -> numpy.ndarray:
		"""Keep the same margin even where the source has less room."""
		region = frame[y:y + height, x:x + width]
		content = cv2.vconcat([region, captions[index]])
		return cv2.copyMakeBorder(
			content, PADDING_PX, PADDING_PX, PADDING_PX, PADDING_PX, cv2.BORDER_CONSTANT, value=background,
		)

	command = ["img2webp", "-loop", str(animation.loop_count), "-lossless"]
	with tempfile.TemporaryDirectory(dir=source.parent) as folder:
		for index, (frame, duration) in enumerate(zip(frames, animation.durations, strict=True)):
			path = pathlib.Path(folder) / f"{index}.png"
			if not cv2.imwrite(str(path), labeled(frame, index)):
				raise ValueError(f"Cannot stage {path}")
			command.extend(["-d", str(duration), str(path)])
		subprocess.run([*command, "-o", str(target)], check=True)

	# Carry the playback audit through to the published file, pixel for pixel.
	ok, cropped = cv2.imreadanimation(str(target))
	if not ok or cropped.loop_count != animation.loop_count or not numpy.array_equal(
		cropped.durations, animation.durations,
	):
		raise ValueError(f"Crop changed playback timing for {source.name}")
	for index, (original, actual) in enumerate(zip(frames, cropped.frames, strict=True)):
		if not numpy.array_equal(labeled(original, index), actual):
			raise ValueError(f"Crop changed {source.name} at frame {index}")


#============================================
def intermediates(state: dict) -> set[str]:
	"""Compare the three- and six-carbon intermediates independently of drawing IDs."""
	graph = rdkit.Chem.RWMol()
	indices = {}
	for atom in state["atoms"]:
		item = rdkit.Chem.Atom(atom["element"])
		item.SetNoImplicit(True)
		item.SetNumExplicitHs(atom["explicit_hydrogens"])
		item.SetFormalCharge(atom["charge"])
		indices[atom["id"]] = graph.AddAtom(item)
	for edge in state["bonds"]:
		bond = edge["bond"]
		order = rdkit.Chem.BondType.values[edge["order"]]
		graph.AddBond(indices[bond["a"]], indices[bond["b"]], order)
	for center in state.get("stereo", []):
		atom = graph.GetAtomWithIdx(indices[center["center"]])
		# RDKit orders ligands by bond insertion, with a label H last. Each
		# swap from the reaction's ligand order reverses the tetrahedral tag.
		neighbors = [other.GetIdx() for other in atom.GetNeighbors()]
		order = [3 if site == "explicit_hydrogen" else neighbors.index(indices[site["atom"]])
			for site in center["ligands"]]
		swaps = sum(a > b for i, a in enumerate(order) for b in order[i + 1:])
		clockwise = (center["parity"] == "clockwise") ^ bool(swaps % 2)
		tag = rdkit.Chem.ChiralType
		atom.SetChiralTag(tag.CHI_TETRAHEDRAL_CW if clockwise else tag.CHI_TETRAHEDRAL_CCW)
	rdkit.Chem.SanitizeMol(graph)
	if any(atom.GetNumRadicalElectrons() for atom in graph.GetAtoms()):
		raise ValueError("Unexpected radical in glycolysis. Check explicit hydrogen counts.")
	# Exclude the methyl-capped cofactors, phosphate, protons and water.
	return {
		rdkit.Chem.MolToSmiles(rdkit.Chem.RemoveHs(part))
		for part in rdkit.Chem.GetMolFrags(graph, asMols=True)
		if sum(atom.GetAtomicNum() == 6 for atom in part.GetAtoms()) in (3, 6)
	}


#============================================
def prepare_scripts(examples: pathlib.Path, scripts: pathlib.Path) -> None:
	"""Include the standalone enolase example alongside the nine gallery scripts."""
	shutil.copytree(examples / "glycolysis", scripts)
	(scripts / "structures").mkdir()
	shutil.copyfile(examples / "structures/enolase.cdml", scripts / "structures/enolase.cdml")
	shutil.copyfile(examples / "enolase.json", scripts / "09_enolase.json")


#============================================
def focus_isomerase(path: pathlib.Path) -> None:
	"""Keep the gallery camera on C1 and C2 between ring opening and closure."""
	script = json.loads(path.read_text(encoding="utf-8"))
	opening, transfer, _ = [step for step in script["steps"] if "to" in step]
	script["initial"] = opening["to"]
	transfer["duration_ms"] = 2800
	transfer["animation"]["commit_ms"] = 1400
	script["steps"] = [{"duration_ms": 1600}, transfer, {"duration_ms": 600}]
	path.write_text(json.dumps(script), encoding="utf-8")


#============================================
def render(cli: pathlib.Path, inputs: list[pathlib.Path], work: pathlib.Path) -> None:
	"""Follow the main substrate through all ten steps, including both branches at aldolase."""
	if [path.stem[:2] for path in inputs] != [f"{step:02}" for step in range(1, 11)]:
		raise ValueError("Expected one reaction script for each glycolysis step from 01 to 10")
	products = set()
	for path in inputs:
		state = json.loads(subprocess.check_output([cli, "reaction", "inspect", path, "--json"]))
		substrate, = intermediates(state["initial"])
		if path != inputs[0] and substrate not in products:
			raise ValueError(f"{path.stem} does not start with the preceding product")
		remaining = products - {substrate}
		products = intermediates(state["steps"][-1]["state"])
		if remaining and remaining != products:
			raise ValueError("Isomerase must yield the same GAP as aldolase")
		# Check the cyclic endpoints above before focusing the staged copy.
		if path.stem == "02_isomerase":
			focus_isomerase(path)
		print(f"Rendering {path.stem}")
		subprocess.run([
			cli, "reaction", "animate", path, "-o", work / f"{path.stem}.webp",
		], check=True)


#============================================
def capture(root: pathlib.Path, work: pathlib.Path) -> None:
	"""Publish only after the whole pathway passes the existing playback audit."""
	scripts = work / "scripts"
	prepare_scripts(root / "examples/reactions", scripts)
	inputs = sorted(scripts.glob("*.json"))
	render(root / "build/bin/ferrum", inputs, work)
	frames = work / "frames"
	subprocess.run([
		"cargo", "run", "--release", "--locked", "-p", "ferrum-api",
		"--example", "reaction_audit", "--", scripts, frames,
	], cwd=root / "packages/ferrum-rust", check=True)
	report = work / "playback.json"
	result = subprocess.run([
		sys.executable, "-m", "measure_stack.reaction_playback", "--capture-dir", frames,
		"--webp-dir", work, "--output", report,
	], cwd=root, check=False)
	if report.exists():
		shutil.copyfile(report, root / "output/glycolysis_playback.json")
	result.check_returncode()
	cropped = work / "cropped"
	cropped.mkdir()
	for path in inputs:
		crop_loop(work / f"{path.stem}.webp", cropped / f"glycolysis_{path.stem}.webp", frames / path.stem)
	destination = root / "docs/screenshots/glycolysis"
	destination.mkdir(parents=True, exist_ok=True)
	for path in cropped.glob("*.webp"):
		shutil.copyfile(path, destination / path.name)


#============================================
def main() -> None:
	"""Keep intermediate scripts and frame captures out of the gallery."""
	repo = subprocess.run(["git", "rev-parse", "--show-toplevel"], check=True, capture_output=True, text=True)
	root = pathlib.Path(repo.stdout.strip())
	(root / "output").mkdir(exist_ok=True)
	with tempfile.TemporaryDirectory(dir=root / "output") as work:
		capture(root, pathlib.Path(work))


if __name__ == "__main__":
	main()
