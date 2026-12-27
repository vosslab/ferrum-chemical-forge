"""Exercise real multi-root SDF document export through the local Ferrum CLI."""

# Standard Library
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile


CDML = """<cdml xmlns="urn:ferrum:cdml" version="26.08">
<molecule id="left" name="Left"><atom id="left-c" name="C"><point x="0" y="0"/></atom></molecule>
<molecule id="right" name="Right"><atom id="right-o" name="O"><point x="80" y="0"/></atom></molecule>
</cdml>"""


#============================================
class DocumentExportSdfE2eError(RuntimeError):
	"""Report one public document SDF CLI contract failure."""


#============================================
def parse_args() -> argparse.Namespace:
	"""Read the already-built local Ferrum executable path."""
	parser = argparse.ArgumentParser(description=__doc__)
	parser.add_argument("--ferrum", required=True, type=Path)
	return parser.parse_args()


#============================================
def invoke(
	ferrum: Path, source: Path, destination: Path, version: str, *molecule_ids: str,
) -> subprocess.CompletedProcess[str]:
	"""Run one real selected-root export with explicit source IDs and SDF syntax."""
	command = [str(ferrum), "document", "export-sdf", "--input", str(source)]
	for molecule_id in molecule_ids:
		command.extend(["--molecule-id", molecule_id])
	command.extend(["--version", version, "--output", str(destination)])
	return subprocess.run(
		command, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False,
	)


#============================================
def record_titles(sdf: str) -> list[str]:
	"""Read the public title line of every complete SDF record."""
	records = [record for record in sdf.split("$$$$\n") if record]
	return [record.split("\n", 1)[0] for record in records]


#============================================
def cdml_molecule(text: str, name: str) -> str:
	"""Extract one converted molecule and give it an authored source ID."""
	start = text.find("<molecule ")
	end = text.find("</molecule>", start)
	if start < 0 or end < 0:
		raise DocumentExportSdfE2eError(f"converted {name} did not contain one molecule")
	molecule = text[start:end + len("</molecule>")]
	identifier = re.search(r'<molecule id="([^"]+)"', molecule)
	if identifier is None:
		raise DocumentExportSdfE2eError(f"converted {name} omitted its molecule ID")
	# Converted records begin their source IDs at zero.  Keep both roots and every
	# source-bond reference distinct before putting them in a single document.
	for source_kind in ("atom", "bond"):
		molecule = molecule.replace(
			f'"ferrum-{source_kind}-v1-', f'"{name}-ferrum-{source_kind}-v1-',
		)
	return molecule.replace(f'id="{identifier.group(1)}"', f'id="{name}"', 1)


#============================================
def stereo_document(ferrum: Path, directory: Path) -> Path:
	"""Create one two-root R/S document through the ordinary public converter."""
	molecules = []
	for name, smiles in (("r", "C[C@H](O)F"), ("s", "C[C@@H](O)F")):
		source = directory / f"{name}.smi"
		destination = directory / f"{name}.cdml"
		source.write_text(smiles + "\n", encoding="utf-8")
		converted = subprocess.run(
			[str(ferrum), "convert", str(source), "--to", "cdml", "-o", str(destination)],
			text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False,
		)
		if converted.returncode != 0 or converted.stderr:
			raise DocumentExportSdfE2eError(
				f"convert {name} to stereo CDML failed: {converted.stderr.strip()}"
			)
		molecules.append(cdml_molecule(destination.read_text(encoding="utf-8"), name))
	document = directory / "stereo-document.cdml"
	document.write_text(
		'<cdml xmlns="urn:ferrum:cdml" '
		'xmlns:ferrum-object="urn:ferrum:document-object:v1" version="26.07">'
		+ "".join(molecules) + "</cdml>",
		encoding="utf-8",
	)
	return document


#============================================
def reopened_stereo(ferrum: Path, source: Path, label: str) -> tuple[str, str]:
	"""Open one exported record and require semantic and visible R/S stereo facts."""
	destination = source.with_suffix(".cdml")
	opened = subprocess.run(
		[str(ferrum), "open", str(source), "-o", str(destination)],
		text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False,
	)
	if opened.returncode != 0 or opened.stderr:
		raise DocumentExportSdfE2eError(
			f"open {label} exported SDF failed: {opened.stderr.strip()}"
		)
	text = destination.read_text(encoding="utf-8")
	parities = re.findall(r'<tetrahedral\b[^>]*\bparity="([^"]+)"', text)
	presentations = re.findall(
		r'<tetrahedralDirectedBond\b[^>]*\bpresentation="([^"]+)"', text,
	)
	if len(parities) != 1 or len(presentations) != 1:
		raise DocumentExportSdfE2eError(
			f"open {label} exported SDF omitted tetrahedral semantics or directed ink"
		)
	if presentations[0] not in {"w1", "h1"}:
		raise DocumentExportSdfE2eError(
			f"open {label} exported SDF used non-directed stereo ink"
		)
	return parities[0], presentations[0]


#============================================
def check_stereo_v2000_export(ferrum: Path, directory: Path) -> None:
	"""Keep multi-root and selected-root V2000 export stereospecific on reimport."""
	document = stereo_document(ferrum, directory)
	destination = directory / "stereo-v2000.sdf"
	exported = invoke(ferrum, document, destination, "v2000", "r", "s")
	if exported.returncode != 0 or exported.stderr:
		raise DocumentExportSdfE2eError(
			f"stereo V2000 document export failed: {exported.stderr.strip()}"
		)
	records = [record for record in destination.read_text(encoding="utf-8").split("$$$$\n") if record]
	if len(records) != 2:
		raise DocumentExportSdfE2eError("stereo V2000 document export omitted a selected root")
	stereo = []
	for index, record in enumerate(records):
		record_path = directory / f"stereo-record-{index}.sdf"
		record_path.write_text(f"{record}$$$$\n", encoding="utf-8")
		stereo.append(reopened_stereo(ferrum, record_path, f"stereo record {index}"))
	if stereo[0] == stereo[1] or stereo[0][0] == stereo[1][0]:
		raise DocumentExportSdfE2eError(
			"stereo V2000 document export made R/S parity or directed ink identical"
		)
	object_ids = re.findall(
		r'<molecule\b[^>]*\bferrum-object:id="([^"]+)"',
		document.read_text(encoding="utf-8"),
	)
	if len(object_ids) != 2:
		raise DocumentExportSdfE2eError("stereo source document omitted selected-root object IDs")
	single_stereo = []
	for index, object_id in enumerate(object_ids):
		destination = directory / f"selected-stereo-{index}.sdf"
		exported = subprocess.run(
			[
				str(ferrum), "document", "export", "--input", str(document),
				"--molecule-id", object_id, "--format", "sdf_v2000", "--output", str(destination),
			],
			text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False,
		)
		if exported.returncode != 0 or exported.stderr:
			raise DocumentExportSdfE2eError(
				f"selected-root stereo V2000 export failed: {exported.stderr.strip()}"
			)
		single_stereo.append(reopened_stereo(ferrum, destination, f"selected stereo {index}"))
	if single_stereo[0] == single_stereo[1] or single_stereo[0][0] == single_stereo[1][0]:
		raise DocumentExportSdfE2eError(
			"selected-root V2000 export made R/S parity or directed ink identical"
		)


#============================================
def reimported_record_smiles(ferrum: Path, source: Path) -> list[str]:
	"""Re-open each published SDF record through the normal CLI interchange parser."""
	records = [record for record in source.read_text(encoding="utf-8").split("$$$$\n") if record]
	smiles: list[str] = []
	for index, record in enumerate(records):
		record_source = source.with_name(f"{source.stem}-record-{index}.sdf")
		record_source.write_text(f"{record}$$$$\n", encoding="utf-8")
		converted = subprocess.run(
			[str(ferrum), "convert", str(record_source), "--to", "smiles", "--json"],
			text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False,
		)
		if converted.returncode != 0:
			raise DocumentExportSdfE2eError(
				f"SDF record re-import did not convert to SMILES: {converted.stderr.strip()}"
			)
		try:
			outcome = json.loads(converted.stdout)["outcome"]
			text = outcome["text"]
		except (json.JSONDecodeError, KeyError, TypeError) as error:
			raise DocumentExportSdfE2eError("SDF record re-import returned no conversion text") from error
		if not isinstance(text, str):
			raise DocumentExportSdfE2eError("SDF record re-import returned non-text conversion output")
		smiles.append(text.strip())
	return smiles


#============================================
def check_successful_export(
	ferrum: Path, source: Path, destination: Path, version: str, syntax: str,
) -> None:
	"""Prove one requested syntax produces canonically ordered complete records."""
	success = invoke(ferrum, source, destination, version, "right", "left")
	if success.returncode != 0:
		raise DocumentExportSdfE2eError(f"{version} selected SDF export failed: {success.stderr.strip()}")
	sdf = destination.read_text(encoding="utf-8")
	if record_titles(sdf) != ["Left", "Right"]:
		raise DocumentExportSdfE2eError(f"{version} records did not use Rust canonical document order")
	if syntax not in sdf:
		raise DocumentExportSdfE2eError(f"{version} export did not contain its requested SDF syntax")
	if version == "v2000" and reimported_record_smiles(ferrum, destination) != ["C", "O"]:
		raise DocumentExportSdfE2eError(
			"SDF record re-import did not retain canonical C then O molecule identity"
		)


#============================================
def main() -> None:
	"""Prove both SDF dialects plus atomic refusal using the local CLI."""
	arguments = parse_args()
	ferrum = arguments.ferrum.resolve()
	if not ferrum.is_file():
		raise DocumentExportSdfE2eError("--ferrum must name an existing executable")
	with tempfile.TemporaryDirectory(prefix="ferrum-document-export-sdf-") as directory:
		temp = Path(directory).resolve()
		source = temp / "document.cdml"
		source.write_text(CDML, encoding="utf-8")
		check_successful_export(ferrum, source, temp / "selected-v2000.sdf", "v2000", "V2000")
		check_successful_export(ferrum, source, temp / "selected-v3000.sdf", "v3000", "V3000")
		check_stereo_v2000_export(ferrum, temp)
		refused_destination = temp / "refused.sdf"
		seeded_destination = b"existing destination must survive refusal\n"
		refused_destination.write_bytes(seeded_destination)
		refused = invoke(ferrum, source, refused_destination, "v3000", "left", "missing")
		if refused.returncode == 0 or not refused.stderr:
			raise DocumentExportSdfE2eError("typed SDF refusal did not report an export error")
		if refused_destination.read_bytes() != seeded_destination:
			raise DocumentExportSdfE2eError("typed SDF refusal changed the existing destination")


if __name__ == "__main__":
	main()
