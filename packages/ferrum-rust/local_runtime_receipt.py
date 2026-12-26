"""Verify the receipt for Ferrum's build-local runtime."""

from __future__ import annotations

import argparse
import importlib
import sys
from pathlib import Path

from engine_lib.local_runtime_receipt import (
	LocalRuntimeReceiptError,
	local_extension_path,
	validate_local_runtime_import,
	write_local_runtime_receipt,
)


#============================================
def check_python(runtime_root: Path | None) -> None:
	"""Check the build interpreter and, after promotion, the caller's native import."""
	if sys.implementation.name != "cpython" or sys.version_info[:2] != (3, 12):
		raise LocalRuntimeReceiptError(f"{sys.executable} must be CPython 3.12")
	if runtime_root is None:
		return
	expected = local_extension_path(runtime_root)
	if not expected.is_file():
		raise LocalRuntimeReceiptError(f"Ferrum local runtime is unavailable: {expected}. Run ./build.sh")
	try:
		module = importlib.import_module("ferrum_chem")
	except ImportError as error:
		raise LocalRuntimeReceiptError(f"Cannot load {expected}: {error}. Run ./build.sh") from error
	if Path(module.__file__).resolve() != expected:
		raise LocalRuntimeReceiptError(f"Expected {expected}, imported {module.__file__}")


#============================================
def main() -> int:
	"""Expose local-runtime receipt operations without building or installing."""
	parser = argparse.ArgumentParser(description="Manage a Ferrum local runtime receipt.")
	parser.add_argument("command", choices=("check-python", "extension-path", "write", "validate"))
	parser.add_argument("--runtime-root", type=Path)
	arguments = parser.parse_args()
	try:
		if arguments.command == "check-python":
			check_python(arguments.runtime_root)
		elif arguments.runtime_root is None:
			parser.error("--runtime-root is required for receipt operations")
		elif arguments.command == "extension-path":
			print(local_extension_path(arguments.runtime_root))
		elif arguments.command == "write":
			write_local_runtime_receipt(arguments.runtime_root)
		else:
			validate_local_runtime_import(arguments.runtime_root)
	except LocalRuntimeReceiptError as error:
		print(f"local runtime receipt error: {error}", file=sys.stderr)
		return 1
	return 0


if __name__ == "__main__":
	raise SystemExit(main())
