#!/usr/bin/env python3
"""Capture fourteen real, completed Ferrum Qt documentation scenes outside the test suite."""

# Standard Library
import argparse
import functools
import pathlib
import sys
import tempfile

# PIP3 modules
import PySide6.QtTest
import PySide6.QtWidgets

# local repo modules
import ferrum_qt.depiction
import ferrum_qt.themes.theme_manager

from ferrum_qt.documentation_capture_models import Scene
from ferrum_qt.documentation_capture_surfaces import CaptureError
import ferrum_qt.gui_capture_scenes as gui_capture_scenes
import ferrum_qt.gui_capture_support as gui_capture_support
import documentation_biomolecule_geometry


REPO_ROOT = pathlib.Path(__file__).resolve().parents[1]
OUTPUT_DIRECTORY = REPO_ROOT / "docs/screenshots/gui"
CAPTURE_TITLE_PREFIX = "Ferrum GUI Tour"
SCENES = (
	Scene(
		"workspace", "Editable sucrose workspace",
		functools.partial(
			gui_capture_scenes._workspace_scene,
			sucrose_source=documentation_biomolecule_geometry.sucrose_source,
		),
	),
	Scene(
		"pentapeptide_import", "Import ANKLE pentapeptide", gui_capture_scenes._pentapeptide_scene,
		ribbon_tab_id="structure",
	),
	Scene(
		"atom_authoring", "Add atom beside sucrose",
		functools.partial(
			gui_capture_scenes._atom_authoring_scene,
			sucrose_source=documentation_biomolecule_geometry.sucrose_source,
		),
		post_prepare=gui_capture_scenes._rearm_atom_authoring, ribbon_tab_id="structure",
	),
	Scene("direct_bond", "Draw direct bond", gui_capture_scenes._direct_bond_scene, ribbon_tab_id="structure"),
	Scene(
		"inserted_cyclohexane", "Insert cyclohexane ring", gui_capture_scenes._inserted_cyclohexane_scene,
		ribbon_tab_id="structure",
	),
	Scene(
		"attached_cyclohexane", "Attach cyclohexane ring", gui_capture_scenes._attached_cyclohexane_scene,
		ribbon_tab_id="structure",
	),
	Scene(
		"template_catalog", "Browse Rust-owned template catalog", gui_capture_scenes._template_catalog_scene,
		overlay_capture=gui_capture_scenes._capture_template_catalog_with_qt, ribbon_tab_id="structure",
	),
	Scene(
		"selected_atom_edit", "Change selected carbon to nitrogen", gui_capture_scenes._selected_atom_edit_scene,
		ribbon_tab_id="structure",
	),
	Scene(
		"smarts_result", "Find DSPC oxygen SMARTS matches",
		functools.partial(
			gui_capture_scenes._smarts_result_scene,
			dspc_source=documentation_biomolecule_geometry.distearoylphosphatidylcholine_source,
			assert_dspc_geometry=documentation_biomolecule_geometry.assert_dspc_geometry,
		),
	),
	Scene(
		"reaction_arrow", "Draw reaction arrow beside sucrose",
		functools.partial(
			gui_capture_scenes._reaction_arrow_scene,
			sucrose_source=documentation_biomolecule_geometry.sucrose_source,
		),
		post_prepare=gui_capture_scenes._retire_presentation_selection, ribbon_tab_id="reactions",
	),
	Scene(
		"presentation_vector", "Show Watson-Crick A-T hydrogen bonds",
		functools.partial(
			gui_capture_scenes._dna_base_pair_scene,
			dna_base_pair_source=documentation_biomolecule_geometry.dna_base_pair_source,
		),
		post_prepare=gui_capture_scenes._retire_presentation_selection, ribbon_tab_id="annotate",
	),
	Scene(
		"cdxml_open", "Open Wavy, Bold, and Dashed ChemDraw bonds", gui_capture_scenes._cdxml_open_scene,
		post_prepare=gui_capture_scenes._verify_cdxml_after_prepare, ribbon_tab_id="structure",
	),
	Scene(
		"view_controls", "Fit DSPC with status-bar view controls",
		functools.partial(
			gui_capture_scenes._dspc_scene,
			dspc_source=documentation_biomolecule_geometry.distearoylphosphatidylcholine_source,
			assert_dspc_geometry=documentation_biomolecule_geometry.assert_dspc_geometry,
		),
		post_prepare=gui_capture_scenes._view_controls_after_prepare, ribbon_tab_id="view",
	),
	Scene(
		"command_palette_reaction", "Discover reaction commands from the live palette",
		functools.partial(
			gui_capture_scenes._reaction_arrow_scene,
			sucrose_source=documentation_biomolecule_geometry.sucrose_source,
		),
		post_prepare=gui_capture_scenes._command_palette_after_prepare,
		overlay_capture=gui_capture_scenes._capture_command_palette_with_qt, ribbon_tab_id="reactions",
	),
)

SCENE_NAMES = tuple(scene.name for scene in SCENES)


#============================================
def _parse_args(argv: list[str] | None = None) -> argparse.Namespace:
	"""Read the bounded local-capture backend choice."""
	parser = argparse.ArgumentParser(description=__doc__)
	ferrum_qt.depiction.add_carbon_option(parser)
	parser.add_argument(
		"--backend", choices=("auto", "easy-screenshot", "qt"), default="auto",
		help="capture backend; auto prefers easy-screenshot then uses Qt QScreen",
	)
	parser.add_argument(
		"--scene", choices=SCENE_NAMES,
		help="capture and publish one named scene without replacing the other tour WebPs",
	)
	parser.add_argument(
		"--theme", choices=("dark", "light"), default="light",
		help="transient application theme used for this capture; defaults to light",
	)
	parser.add_argument(
		"--ribbon-tab",
		help="stable ribbon tab ID overriding the task tab declared by each capture scene",
	)
	parser.add_argument("--list", action="store_true", help="print scene names without launching Ferrum")
	parser.add_argument(
		"--output-directory", type=pathlib.Path,
		help="destination for captured WebPs; defaults to docs/screenshots/gui",
	)
	return parser.parse_args(argv)


#============================================
def main(
		output_directory: pathlib.Path | None = None, argv: list[str] | None = None,
		) -> int:
	"""Create each real GUI state, stage it, then publish to an explicit destination."""
	args = _parse_args(argv)
	if args.list:
		print("\n".join(SCENE_NAMES))
		return 0
	if args.output_directory is not None:
		destination = args.output_directory
	elif output_directory is not None:
		destination = output_directory
	else:
		destination = OUTPUT_DIRECTORY
	application = PySide6.QtWidgets.QApplication.instance()
	if application is None:
		application = PySide6.QtWidgets.QApplication(sys.argv[:1])
	application.setApplicationName("Ferrum")
	ferrum_qt.depiction.configure_carbon_labels(application, args.explicit_carbons)
	theme_manager = ferrum_qt.themes.theme_manager.ThemeManager(application)
	theme_manager.apply_transient_theme(args.theme)
	scenes = tuple(scene for scene in SCENES if args.scene is None or scene.name == args.scene)
	backends: set[str] = set()
	with tempfile.TemporaryDirectory(prefix="ferrum_gui_screenshots_") as temporary:
		staged = pathlib.Path(temporary)
		for scene in scenes:
			print(f"=== Ferrum GUI scene: {scene.name} (create) ===", flush=True)
			workspace = staged / scene.name
			workspace.mkdir()
			window = scene.create(application, theme_manager, workspace)
			window.setWindowTitle(f"{CAPTURE_TITLE_PREFIX}: {scene.caption}")
			show_grid = gui_capture_support._find_action(window, "Show Hex Grid")
			if show_grid.isChecked():
				show_grid.trigger()
			gui_capture_support._prepare_documentation_capture(window, application)
			gui_capture_support._arrange_documentation_docks(window, application)
			PySide6.QtTest.QTest.qWait(75)
			ribbon_tab_id = args.ribbon_tab if args.ribbon_tab is not None else scene.ribbon_tab_id
			gui_capture_support._expose_ribbon_tab(window, ribbon_tab_id)
			if scene.post_prepare is not None:
				scene.post_prepare(window, application)
			gui_capture_support._expose_ribbon_tab(window, ribbon_tab_id)
			output = staged / f"{scene.name}.png"
			print(f"=== Ferrum GUI scene: {scene.name} (capture) ===", flush=True)
			try:
				backends.add(gui_capture_support._capture(
					window, output, args.backend, ribbon_tab_id, scene.overlay_capture,
				))
			finally:
				gui_capture_support._close_window(window, application)
			print(f"=== Ferrum GUI scene: {scene.name} (staged) ===", flush=True)
		gui_capture_support._publish(staged, tuple(scene.name for scene in scenes), destination)
	print(f"Captured {len(scenes)} Ferrum GUI tour WebPs with {', '.join(sorted(backends))}.")
	return 0


if __name__ == "__main__":
	try:
		raise SystemExit(main())
	except CaptureError as error:
		print(f"GUI screenshot capture error: {error}", file=sys.stderr)
		raise SystemExit(1) from error
