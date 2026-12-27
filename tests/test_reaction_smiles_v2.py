"""Exercise mapped hydrogen and stereochemistry through the staged CLI.

Run this native integration check explicitly after ``./build.sh``:

    source source_me.sh && python3 tests/test_reaction_smiles_v2.py

The mapped inputs cover a proton transfer and equivalent SMILES that generate
different drawing orientations.
"""

# Standard Library
import json
import pathlib
import subprocess  # nosec B404 - fixed-argv local staged CLI invocation below.
import sys
import tempfile


_REPOSITORY = pathlib.Path(__file__).resolve().parents[1]
_FERRUM = _REPOSITORY / "build/bin/ferrum"


#============================================
class ReactionSmilesV2Error(RuntimeError):
	"""Report one broken staged reaction contract."""


#============================================
def _reaction(initial: str, target: str) -> dict[str, object]:
	"""Return a transition between two mapped SMILES drawings."""
	return {
		"schema": "ferrum-reaction-v2",
		"initial": {"smiles": initial},
		"canvas": {"width": 640, "height": 360, "background": "#ffffff"},
		"timing": {"fps": 20, "end_hold_ms": 200},
		"steps": [{
			"duration_ms": 1200,
			"to": {"smiles": target},
			"animation": {
				"style": "energetic", "intensity": 0.8, "commit_ms": 600,
			},
		}],
	}


#============================================
def _run(directory: pathlib.Path, *arguments: str) -> subprocess.CompletedProcess[bytes]:
	"""Run one fixed public CLI command in its test-owned directory."""
	return subprocess.run(
		[_FERRUM, "reaction", *arguments], cwd=directory, check=False,
		stdout=subprocess.PIPE, stderr=subprocess.PIPE,
	)


#============================================
def _require_success(result: subprocess.CompletedProcess[bytes], label: str) -> bytes:
	"""Return standard output or raise a focused public-command diagnostic."""
	if result.returncode != 0:
		diagnostic = result.stderr.decode("utf-8", errors="replace").strip()
		raise ReactionSmilesV2Error(
			f"{label} exited {result.returncode}: {diagnostic}",
		)
	if result.stderr:
		raise ReactionSmilesV2Error(
			f"{label} wrote an unexpected diagnostic: "
			f"{result.stderr.decode('utf-8', errors='replace').strip()}",
		)
	return result.stdout


#============================================
def _require_refusal(
		result: subprocess.CompletedProcess[bytes], diagnostic: str, label: str,
		) -> None:
	"""Require the public CLI to identify one invalid mapped-identity input."""
	if result.returncode == 0:
		raise ReactionSmilesV2Error(f"{label} unexpectedly succeeded")
	if result.stdout:
		raise ReactionSmilesV2Error(f"{label} wrote output while refusing input")
	actual = result.stderr.decode("utf-8", errors="replace")
	if diagnostic not in actual:
		raise ReactionSmilesV2Error(
			f"{label} diagnostic did not contain {diagnostic!r}: {actual.strip()}",
		)


#============================================
def _frame(directory: pathlib.Path, milliseconds: int) -> dict[str, object]:
	"""Read one public sampled frame from the staged CLI."""
	result = _run(
		directory, "inspect", "reaction.json", "--at-ms", str(milliseconds), "--json",
	)
	value = json.loads(_require_success(result, f"inspect at {milliseconds} ms"))
	if not isinstance(value, dict):
		raise ReactionSmilesV2Error("reaction inspect did not return a JSON object")
	return value


#============================================
def _hydrogen_topology(frame: dict[str, object]) -> tuple[set[str], set[frozenset[str]]]:
	"""Return atom IDs and bonds incident to the mapped explicit hydrogen."""
	atoms = frame.get("atoms")
	bonds = frame.get("bonds")
	if not isinstance(atoms, list) or not isinstance(bonds, list):
		raise ReactionSmilesV2Error("sampled frame omitted atom or bond facts")
	atom_ids = {
		atom["id"] for atom in atoms
		if isinstance(atom, dict) and isinstance(atom.get("id"), str)
	}
	hydrogen = next((
		atom for atom in atoms
		if isinstance(atom, dict) and atom.get("id") == "smiles/3"
	), None)
	if hydrogen is None:
		raise ReactionSmilesV2Error("mapped explicit hydrogen smiles/3 disappeared")
	if hydrogen.get("element") != "H":
		raise ReactionSmilesV2Error(f"mapped atom smiles/3 is not H: {hydrogen!r}")
	edges = set()
	for bond in bonds:
		if not isinstance(bond, dict):
			raise ReactionSmilesV2Error("sampled frame has a non-object bond")
		pair = bond.get("bond")
		if not isinstance(pair, dict):
			raise ReactionSmilesV2Error(f"sampled bond omitted its pair: {bond!r}")
		ends = pair.get("a"), pair.get("b")
		if not all(isinstance(end, str) for end in ends):
			raise ReactionSmilesV2Error(f"sampled bond has invalid atom IDs: {bond!r}")
		if "smiles/3" in ends:
			edges.add(frozenset(ends))
	return atom_ids, edges


#============================================
def _write_reaction(directory: pathlib.Path, initial: str, target: str) -> None:
	"""Write one test-owned public reaction script."""
	(directory / "reaction.json").write_text(
		json.dumps(_reaction(initial, target), indent=2) + "\n", encoding="utf-8",
	)


#============================================
def _check_reordered_inputs(directory: pathlib.Path) -> None:
	"""Atom order must preserve alkene geometry and avoid false aromatic edits."""
	_write_reaction(
		directory, r"[CH3:1]/[CH:2]=[CH:3]\[CH3:4]", r"[CH3:4]\[CH:3]=[CH:2]/[CH3:1]",
	)
	_require_success(_run(directory, "validate", "reaction.json"), "reordered cis alkene")
	for time in (0, 600, 1200):
		stereo = _frame(directory, time).get("stereo", [])
		if len(stereo) != 1 or stereo[0].get("configuration") != "z":
			raise ReactionSmilesV2Error(f"lost Z configuration at {time} ms: {stereo!r}")
	phenoxide = "[c:1]1([O-:7])[cH:2][cH:3][cH:4][cH:5][cH:6]1.[H+:8]"
	phenol = "[cH:2]1[cH:3][cH:4][cH:5][cH:6][c:1]1[O:7][H:8]"
	for initial, target, before, after in ((phenoxide, phenol, None, 1), (phenol, phenoxide, 1, None)):
		_write_reaction(directory, initial, target)
		_require_success(_run(directory, "validate", "reaction.json"), "free proton motion")
		result = _run(directory, "inspect", "reaction.json", "--json")
		step = json.loads(_require_success(result, "reordered phenol"))["steps"][0]
		changes = step["bond_changes"]
		if len(changes) != 1 or set(changes[0]["bond"].values()) != {"smiles/7", "smiles/8"}:
			raise ReactionSmilesV2Error(f"only O-H should change on the ring: {changes!r}")
		if (changes[0]["before"], changes[0]["after"]) != (before, after):
			raise ReactionSmilesV2Error(f"incorrect O-H transition: {changes!r}")


#============================================
def _check_steroid_rotation(directory: pathlib.Path) -> None:
	"""Cholic acid needs neighboring hydrogen placements that stay clear together."""
	cholic_acid = (
		"C[C@H](CCC(=O)[OH])[C@H]1CC[C@@H]2[C@@]1([C@H](C[C@H]3[C@H]2"
		"[C@@H](C[C@H]4[C@@]3(CC[C@H](C4)[OH])C)[OH])[OH])C"
	)
	pose = {
		"schema": "ferrum-reaction-v2",
		"initial": {"smiles": cholic_acid},
		"steps": [{"duration_ms": 400, "motions": [{
			"kind": "rotate_group", "atoms": {"fragment": "smiles/1"},
			"center": {"x": 640, "y": 320}, "degrees": 12,
		}]}],
	}
	(directory / "reaction.json").write_text(json.dumps(pose), encoding="utf-8")
	_require_success(_run(directory, "validate", "reaction.json"), "cholic acid rotation")
	if len(_frame(directory, 200).get("stereo", [])) != 11:
		raise ReactionSmilesV2Error("cholic acid lost a stereocenter during rotation")


#============================================
def main() -> int:
	"""Exercise mapped identity, stereochemistry, rendering, and refusal."""
	if not _FERRUM.is_file():
		raise ReactionSmilesV2Error(
			f"missing staged Ferrum CLI: {_FERRUM}; run ./build.sh first",
		)
	with tempfile.TemporaryDirectory(prefix="ferrum-reaction-smiles-v2-") as temporary:
		directory = pathlib.Path(temporary)
		_check_reordered_inputs(directory)
		_check_steroid_rotation(directory)
		_write_reaction(
			directory,
			"[CH3:1][O-:2].[H+:3]",
			"[CH3:1][O:2][H:3]",
		)
		validation = json.loads(_require_success(
			_run(directory, "validate", "reaction.json", "--json"), "mapped-H validation",
		))
		if validation != {"valid": True}:
			raise ReactionSmilesV2Error(f"mapped-H validation changed: {validation!r}")
		initial_atoms, initial_edges = _hydrogen_topology(_frame(directory, 0))
		product_atoms, product_edges = _hydrogen_topology(_frame(directory, 1200))
		if initial_atoms != product_atoms or initial_atoms != {
			"smiles/1", "smiles/2", "smiles/3",
		}:
			raise ReactionSmilesV2Error(
			f"mapped atom identities changed: {initial_atoms!r} -> {product_atoms!r}",
		)
		if initial_edges or product_edges != {frozenset(("smiles/2", "smiles/3"))}:
			raise ReactionSmilesV2Error(
			f"mapped H bond did not form once: {initial_edges!r} -> {product_edges!r}",
		)
		svg = _require_success(
			_run(directory, "render", "reaction.json", "--at-ms", "900", "--to", "svg"),
			"mapped-H SVG render",
		)
		if not svg.startswith(b"<svg") or svg.count(b'data-ferrum-space="atom-local"') != 3:
			raise ReactionSmilesV2Error("mapped-H SVG did not render three atom-local labels")

		_write_reaction(
			directory,
			"[CH3:1][O-:2].[H+:3]",
			"[CH3:1][O-:2].[2H+:3]",
		)
		_require_refusal(
			_run(directory, "validate", "reaction.json"),
			"changes element, isotope, or authored hydrogen count",
			"isotope-changing mapped hydrogen",
		)
		_write_reaction(
			directory,
			"[CH3:1][O-:2].[H+:3]",
			"[CH3:1][O-:2]",
		)
		_require_refusal(
			_run(directory, "validate", "reaction.json"),
			"atom mapping must cover every atom",
			"target that loses mapped hydrogen",
		)
		_write_reaction(
			directory,
			"[CH3:1][O-:2].[H+:3]",
			"[CH3:1][O:2][H:2]",
		)
		_require_refusal(
			_run(directory, "validate", "reaction.json"),
			"repeats atom map number 2",
			"duplicate target atom map",
		)
	print("mapped hydrogen and stereochemistry reaction CLI checks OK")
	return 0


#============================================
if __name__ == "__main__":
	try:
		raise SystemExit(main())
	except ReactionSmilesV2Error as error:
		print(f"reaction SMILES v2 test: {error}", file=sys.stderr)
		raise SystemExit(1) from error
