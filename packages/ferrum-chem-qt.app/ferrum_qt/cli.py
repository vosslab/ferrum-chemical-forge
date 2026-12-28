"""Command-line interface for Ferrum."""

# Standard Library
import argparse
import math
import sys

# local repo modules
import ferrum_qt.depiction
import ferrum_qt.versioning


#============================================
def parse_args() -> argparse.Namespace:
	"""Parse command-line arguments.

	Returns:
		Parsed argument namespace with version flag and file list.
	"""
	parser = argparse.ArgumentParser(
		prog="ferrum-qt",
		description="Ferrum - 2D molecular structure editor",
	)
	parser.add_argument(
		'-v', '--version',
		action='version',
		version=f"Ferrum {ferrum_qt.versioning.application_version()}",
	)
	parser.add_argument(
		'--smoke-exit',
		type=float,
		default=None,
		help="Exit normally after this many seconds; used by controlled bundle smoke checks.",
	)
	parser.add_argument(
		'--smoke-receipt',
		default=None,
		help="Write a successful controlled-smoke completion receipt to this path.",
	)
	ferrum_qt.depiction.add_carbon_option(parser)
	parser.add_argument(
		'files',
		nargs='*',
		help="CDML files to open on launch",
	)
	args = parser.parse_args()
	if args.smoke_exit is not None and (
		not math.isfinite(args.smoke_exit) or args.smoke_exit <= 0.0
	):
		parser.error("--smoke-exit must be a finite positive number of seconds")
	if args.smoke_receipt is not None and args.smoke_exit is None:
		parser.error("--smoke-receipt requires --smoke-exit")
	return args


#============================================
def main() -> None:
	"""Entry point for the Ferrum CLI."""
	args = parse_args()
	# Import exactly one native-first product boundary after lightweight CLI handling.
	import ferrum_qt.app
	exit_code = ferrum_qt.app.main(
		args.files, args.smoke_exit, args.smoke_receipt, explicit_carbons=args.explicit_carbons,
	)
	sys.exit(exit_code)
