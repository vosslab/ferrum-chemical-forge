"""Check the installed Ferrum wheel from inside its isolated interpreter."""

# Standard Library
import sys
import pathlib

# Installed wheel
import ferrum_chem
import ferrum_chem.ferrum_chem


#============================================
def main() -> None:
	"""Verify the native module location and a minimal document session."""
	expected_root = pathlib.Path(sys.argv[1]).resolve()
	native_path = pathlib.Path(ferrum_chem.ferrum_chem.__file__).resolve()
	if not native_path.is_relative_to(expected_root):
		raise SystemExit(f"wheel verification imported outside isolated venv: {native_path}")
	session = ferrum_chem.DocumentSession.create_empty_document_v1()
	if session.snapshot().revision != 0:
		raise SystemExit("wheel verification received an invalid empty-document revision")
	print(native_path)


if __name__ == "__main__":
	main()
