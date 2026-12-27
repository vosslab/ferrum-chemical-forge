"""Keep Ferrum release inputs within the Ferrum Python namespace boundary."""

# Standard Library
import ast
import os
import re

# local repo modules
import file_utils


REPO_ROOT = file_utils.get_repo_root()
EXTERNAL_PRODUCT_MODULE_NAMES = frozenset({"oasa", "bkchem"})
ARCHIVAL_PROVENANCE_PREFIXES = ("OTHER_REPOS/",)
MANIFEST_FILENAMES = frozenset({
	"cargo.lock",
	"cargo.toml",
	"pipfile",
	"poetry.lock",
	"pyproject.toml",
	"requirements-dev.txt",
	"requirements.txt",
	"setup.cfg",
	"setup.py",
})
WORD_RE = re.compile(r"[A-Za-z0-9]+")


#============================================
def external_product_terms(value: str) -> set[str]:
	"""Match complete tokens in dotted imports, paths and dependency names."""
	return set(WORD_RE.findall(value.lower())) & EXTERNAL_PRODUCT_MODULE_NAMES


#============================================
def python_terms(source: str, rel: str) -> set[str]:
	"""Check the module path and actual imports, allowing historical prose."""
	terms = external_product_terms(rel)
	for node in file_utils.iter_imports(ast.parse(source, filename=rel)):
		if isinstance(node, ast.Import):
			for alias in node.names:
				terms.update(external_product_terms(alias.name))
		elif node.module is not None:
			terms.update(external_product_terms(node.module))
	return terms


#============================================
def test_ferrum_python_release_inputs_use_ferrum_namespace() -> None:
	"""Keep external products out of live Python modules and dependency manifests."""
	violations = {}
	for rel in file_utils.list_tracked_files(REPO_ROOT):
		if rel.startswith(ARCHIVAL_PROVENANCE_PREFIXES):
			continue
		filename = os.path.basename(rel).lower()
		requirements = filename.startswith("pip_requirements") and filename.endswith(".txt")
		if not (rel.endswith(".py") or filename in MANIFEST_FILENAMES or requirements):
			continue
		path = os.path.join(REPO_ROOT, rel)
		if not os.path.isfile(path):
			continue
		with open(path, "r", encoding="utf-8") as handle:
			source = handle.read()
		terms = python_terms(source, rel) if rel.endswith(".py") else external_product_terms(source)
		if terms:
			violations[rel] = sorted(terms)
	assert not violations, f"Ferrum Python namespace boundary violations: {violations}"
