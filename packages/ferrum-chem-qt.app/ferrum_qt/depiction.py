"""Launch options shared by Ferrum Qt and the documentation capture tool."""

# Standard Library
import argparse


#============================================
def add_carbon_option(parser: argparse.ArgumentParser) -> None:
	"""Offer the same opt-in for each Qt entry point."""
	parser.add_argument(
		"--explicit-carbons", action="store_true",
		help="Show ordinary carbon labels instead of skeletal vertices.",
	)


#============================================
def configure_carbon_labels(application: object, explicit: bool) -> None:
	"""Keep the launch preference on the application, outside saved drawings."""
	application.setProperty("explicitCarbons", explicit)


#============================================
def use_skeletal_carbons() -> bool:
	"""Read the launch preference on the GUI thread before creating a session."""
	import PySide6.QtCore
	application = PySide6.QtCore.QCoreApplication.instance()
	return application is None or not application.property("explicitCarbons")
