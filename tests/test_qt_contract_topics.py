"""Protect the Qt contract topic map and its public ownership boundaries."""

# Standard Library
import pathlib
import re


REPOSITORY_ROOT = pathlib.Path(__file__).resolve().parents[1]
DOCUMENTS_DIRECTORY = REPOSITORY_ROOT / "docs"
QT_CONTRACT_PATH = DOCUMENTS_DIRECTORY / "QT_CONTRACT.md"
TOPIC_MAP_LINKS = (
	"QT_DOCUMENT_AND_RENDER_CONTRACT.md",
	"QT_INTERACTION_CONTRACT.md",
	"QT_RUNTIME_CONTRACT.md",
	"QT_PRODUCT_CONTRACT.md",
)
TOPIC_HEADINGS = (
	("QT_DOCUMENT_AND_RENDER_CONTRACT.md", "Session observations"),
	("QT_DOCUMENT_AND_RENDER_CONTRACT.md", "Render-plan painter"),
	("QT_INTERACTION_CONTRACT.md", "Selection and interaction"),
	("QT_INTERACTION_CONTRACT.md", "Bond presentation editing"),
	("QT_RUNTIME_CONTRACT.md", "Workers and UI thread"),
	("QT_RUNTIME_CONTRACT.md", "Command discovery and reference"),
	("QT_RUNTIME_CONTRACT.md", "Native Open lifecycle"),
	("QT_PRODUCT_CONTRACT.md", "Authoring ribbon presentation"),
	("QT_PRODUCT_CONTRACT.md", "Visible state model"),
	("QT_PRODUCT_CONTRACT.md", "Native product boundary"),
	("QT_PRODUCT_CONTRACT.md", "Verification evidence"),
)


#============================================
def topic_map_links(contract_text: str) -> tuple[str, ...]:
	"""Return the topic-contract links published in the Topic map."""
	topic_map = contract_text.split("## Topic map\n", 1)[1]
	links = re.findall(r"\]\((QT_[A-Z_]+_CONTRACT\.md)\)", topic_map)
	return tuple(links)


#============================================
def test_qt_contract_topic_map_links_are_live() -> None:
	"""Keep every published Qt topic-contract link present and resolvable."""
	contract_text = QT_CONTRACT_PATH.read_text(encoding="utf-8")
	links = topic_map_links(contract_text)

	assert links == TOPIC_MAP_LINKS
	for link in links:
		assert (DOCUMENTS_DIRECTORY / link).is_file(), f"Topic map link is not live: {link}"


#============================================
def test_qt_contract_moved_headings_have_one_mapped_owner() -> None:
	"""Keep each moved public heading owned by exactly one reachable topic contract."""
	contract_text = QT_CONTRACT_PATH.read_text(encoding="utf-8")
	links = topic_map_links(contract_text)
	topic_texts = {
		link: (DOCUMENTS_DIRECTORY / link).read_text(encoding="utf-8")
		for link in links
	}
	for owner, heading in TOPIC_HEADINGS:
		heading_text = f"## {heading}\n"
		occurrences = sum(text.count(heading_text) for text in topic_texts.values())

		assert owner in links, f"{heading!r} owner is not reachable from the Topic map"
		assert topic_texts[owner].count(heading_text) == 1, (
			f"{heading!r} is not owned once by {owner}"
		)
		assert occurrences == 1, f"{heading!r} has {occurrences} topic-contract owners"
