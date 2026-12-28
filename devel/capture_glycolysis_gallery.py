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
import rdkit.Chem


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
	"""Reuse the aldolase segment and enolase example alongside the eight single-step scripts."""
	shutil.copytree(examples / "glycolysis", scripts)
	(scripts / "structures").mkdir()
	for name in ("fructose_1_6_bisphosphate.cdml", "enolase.cdml"):
		shutil.copyfile(examples / "structures" / name, scripts / "structures" / name)
	shutil.copyfile(examples / "enolase.json", scripts / "09_enolase.json")

	# Stop at the first target drawing, where triose phosphate isomerase takes over.
	aldolase = json.loads((examples / "glycolysis.json").read_text(encoding="utf-8"))
	steps = aldolase["steps"]
	aldolase["initial"] = {"cdml_file": "04_fbp_ring.cdml"}
	aldolase["steps"] = [
		{
			"duration_ms": 940,
			"to": {"cdml_file": "structures/fructose_1_6_bisphosphate.cdml"},
			"animation": {"style": "instant"},
		},
	] + steps[:next(i for i, step in enumerate(steps) if "to" in step)]
	aldolase["timing"]["end_hold_ms"] = 1800
	(scripts / "04_aldolase.json").write_text(json.dumps(aldolase), encoding="utf-8")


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
	for path in inputs:
		target = root / "docs/screenshots" / f"glycolysis_{path.stem}.webp"
		shutil.copyfile(work / f"{path.stem}.webp", target)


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
