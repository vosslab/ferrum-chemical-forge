"""Lock the dedicated Rust ownership boundary for Ferrum's Maturin wheel."""

# Standard Library
import os
import tomllib

# local repo modules
import file_utils


REPO_ROOT = file_utils.get_repo_root()
PYPROJECT_PATH = os.path.join(
	REPO_ROOT,
	"packages/ferrum-rust/crates/api/python/pyproject.toml",
)
EXTENSION_MANIFEST_PATH = os.path.join(
	REPO_ROOT,
	"packages/ferrum-rust/crates/api-python/Cargo.toml",
)


#============================================
def load_toml(path: str) -> dict:
	"""Return one checked-in TOML document."""
	with open(path, "rb") as handle:
		return tomllib.load(handle)


#============================================
def test_maturin_project_selects_the_dedicated_extension_crate() -> None:
	"""Keep ordinary Rust linking separate from the CPython wheel owner."""
	project = load_toml(PYPROJECT_PATH)
	maturin = project["tool"]["maturin"]
	extension = load_toml(EXTENSION_MANIFEST_PATH)

	selected = os.path.join(os.path.dirname(PYPROJECT_PATH), maturin["manifest-path"])
	assert os.path.samefile(selected, EXTENSION_MANIFEST_PATH)
	assert maturin["bindings"] == "pyo3"
	assert maturin["module-name"] == extension["lib"]["name"] == "ferrum_chem"
	assert "cdylib" in extension["lib"]["crate-type"]
