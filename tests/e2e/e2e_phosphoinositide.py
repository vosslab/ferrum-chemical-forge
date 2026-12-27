"""Exercise the matched structures, their ordinary layouts and their selected-root exports."""

# Standard Library
import pathlib
import subprocess
import sys
import tempfile

# PIP3 modules
import yaml

# Local modules
if __package__ is None:
	sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from e2e import stereo_cli


EXAMPLE = pathlib.Path(__file__).resolve().parents[2] / "examples/structures/phosphoinositide"


#============================================
def main() -> None:
	"""Render every participant and verify stereochemistry across all three placement routes."""
	ferrum = stereo_cli.executable(__doc__)
	data = yaml.safe_load((EXAMPLE / "source.yaml").read_text(encoding="utf-8"))
	structures = data["structures"]
	parent = stereo_cli.Molecule(
		"pip2_18_0_20_4", structures["pip2_18_0_20_4"]["smiles"], 69, 69,
		{21, *range(28, 34)}, {53: "Z", 56: "Z", 59: "Z", 62: "Z"},
	)
	dag = stereo_cli.Molecule(
		"dag_18_0_20_4", structures["dag_18_0_20_4"]["smiles"], 46, 45,
		{21}, {30: "Z", 33: "Z", 36: "Z", 39: "Z"},
	)
	ip3 = stereo_cli.Molecule("ip3_145", structures["ip3_145"]["smiles"], 24, 24, set(range(6)), {})
	with tempfile.TemporaryDirectory(prefix="ferrum-mapped-", dir="/private/tmp") as temporary:
		subprocess.run(
			[sys.executable, str(EXAMPLE / "generate_matched_views.py"), "--output-dir", temporary],
			check=True,
		)
		for case in (parent, dag, ip3):
			document = pathlib.Path(temporary) / f"{case.name}.cdml"
			stereo_cli.checked_drawings(ferrum, case, matched=document)


if __name__ == "__main__":
	main()
