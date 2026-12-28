"""Installed-wheel checks for empty sessions and explicit CDML/CD-SVG admission."""

from __future__ import annotations

from pathlib import Path
import sys

import pytest

import ferrum_chem


CDML = b'<cdml xmlns="urn:ferrum:cdml" version="1.0"/>'
CDSVG = (
	b'<svg xmlns="http://www.w3.org/2000/svg">'
	b'<cdml xmlns="urn:ferrum:cdml" version="1.0"/>'
	b'</svg>'
)
TWO_RECORD_SDF = """ethanol
  Ferrum

  3  2  0  0  0  0  0  0  0  0999 V2000
    0.0000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    1.5000    0.0000    0.0000 C   0  0  0  0  0  0  0  0  0  0  0  0
    3.0000    0.0000    0.0000 O   0  0  0  0  0  0  0  0  0  0  0  0
  1  2  1  0
  2  3  1  0
M  END
$$$$
water
  Ferrum

  1  0  0  0  0  0  0  0  0  0999 V2000
    0.0000    0.0000    0.0000 O   0  0  0  0  0  0  0  0  0  0  0  0
M  END
$$$$
"""


def budget(byte_limit: int = 10_000) -> ferrum_chem.XmlInputBudgetV1:
	"""A test-only complete policy; production callers must select their own limits."""
	return ferrum_chem.XmlInputBudgetV1(byte_limit, 100, 20, 100, 1_000)


def assert_input_error_shape(
	error: ferrum_chem.DocumentInputError,
	*,
	origin: str,
	stage: str,
	limit: int | None,
	actual: int | None,
	observed_at_least: int | None,
) -> None:
	"""Every typed ingress rejection exposes the same inspectable attribute shape."""
	assert error.origin == origin
	assert error.stage == stage
	assert error.limit == limit
	assert error.actual == actual
	assert error.observed_at_least == observed_at_least


def local_open_handle(suffix: str) -> object:
	"""Return the one opaque V2 File/Open handle issued for ``suffix``."""
	for descriptor in ferrum_chem.DocumentSession.local_document_open_descriptors_v2():
		if suffix in descriptor.suffixes:
			return descriptor.route_handle
	raise AssertionError(f"Ferrum did not issue a V2 File/Open route for {suffix}")


def test_budget_is_frozen_exact_and_extension_owned() -> None:
	value = budget()

	assert value.__class__.__module__ == "ferrum_chem"
	assert value.max_utf8_bytes == 10_000
	with pytest.raises(AttributeError):
		value.max_depth = 1
	for invalid in (True, -1, 2**200):
		with pytest.raises(TypeError):
			ferrum_chem.XmlInputBudgetV1(invalid, 1, 1, 1, 1)


@pytest.mark.parametrize(
	("paper_type", "dimensions"),
	[("Letter", (215.9, 279.4)), ("A5", (148.0, 210.0))],
)
def test_empty_session_with_a_fixed_catalog_page(
		paper_type: str, dimensions: tuple[float, float],
		) -> None:
	session = ferrum_chem.DocumentSession.create_empty_document_v1(paper_type=paper_type)
	observation = session.observe(0)
	snapshot = observation.snapshot
	layout = observation.projection.paper_layout
	assert (snapshot.revision, snapshot.is_dirty) == (0, False)
	assert not session.can_undo and not session.can_redo
	assert layout.paper_present
	assert layout.paper_attributes.type_name == paper_type
	assert layout.paper_attributes.orientation == "portrait"
	assert (layout.page.width_mm, layout.page.height_mm) == dimensions
	assert layout.page.issue is None


@pytest.mark.parametrize(
	("paper_type", "reason"),
	[("letter", "unsupported"), ("custom", "requires dimensions")],
)
def test_empty_session_requires_a_fixed_catalog_page_name(paper_type: str, reason: str) -> None:
	with pytest.raises(ferrum_chem.OperationValidationError, match=reason):
		ferrum_chem.DocumentSession.create_empty_document_v1(paper_type=paper_type)


def test_empty_session_without_a_paper_option_keeps_the_implicit_page() -> None:
	session = ferrum_chem.DocumentSession.create_empty_document_v1()
	layout = session.observe(0).projection.paper_layout
	assert not layout.paper_present
	assert layout.effective_paper_attributes.type_name == "A4"
	assert layout.effective_paper_attributes.orientation == "portrait"


def test_cdml_bytes_are_exact_and_ordinary_load_stays_available() -> None:
	session = ferrum_chem.DocumentSession.load_utf8_bytes_with_budget(CDML, budget())
	assert session.snapshot().revision == 0
	assert ferrum_chem.DocumentSession.load(CDML.decode("ascii")).snapshot().revision == 0
	assert "unbounded compatibility" in ferrum_chem.DocumentSession.load.__doc__

	class BytesSubclass(bytes):
		pass

	for invalid in (bytearray(CDML), memoryview(CDML), BytesSubclass(CDML), CDML.decode("ascii")):
		with pytest.raises(TypeError):
			ferrum_chem.DocumentSession.load_utf8_bytes_with_budget(invalid, budget())
	with pytest.raises(TypeError):
		ferrum_chem.DocumentSession.load_utf8_bytes_with_budget(CDML, object())


def test_over_budget_utf8_and_dtd_fail_as_typed_input_without_session() -> None:
	with pytest.raises(ferrum_chem.DocumentInputError) as over_budget:
		ferrum_chem.DocumentSession.load_utf8_bytes_with_budget(CDML, budget(len(CDML) - 1))
	assert_input_error_shape(
		over_budget.value,
		origin="bytes",
		stage="bytes",
		limit=len(CDML) - 1,
		actual=None,
		observed_at_least=len(CDML),
	)
	assert CDML.decode("ascii") not in str(over_budget.value)

	with pytest.raises(ferrum_chem.DocumentInputError) as invalid_utf8:
		ferrum_chem.DocumentSession.load_utf8_bytes_with_budget(b"\xff", budget(1))
	assert_input_error_shape(
		invalid_utf8.value,
		origin="bytes",
		stage="utf8",
		limit=None,
		actual=None,
		observed_at_least=None,
	)
	dtd = b'<!DOCTYPE cdml><cdml xmlns="urn:ferrum:cdml" version="1.0"/>'
	with pytest.raises(ferrum_chem.DocumentInputError) as dtd_error:
		ferrum_chem.DocumentSession.load_utf8_bytes_with_budget(dtd, budget(len(dtd)))
	assert_input_error_shape(
		dtd_error.value,
		origin="bytes",
		stage="cdml",
		limit=None,
		actual=None,
		observed_at_least=None,
	)


def test_cdsvg_wrapper_and_payload_budgets_remain_independent() -> None:
	session = ferrum_chem.DocumentSession.load_cdsvg_utf8_bytes_with_budget(
		CDSVG,
		budget(len(CDSVG)),
		budget(10_000),
	)
	assert session.snapshot().revision == 0

	with pytest.raises(ferrum_chem.DocumentInputError) as wrapper_error:
		ferrum_chem.DocumentSession.load_cdsvg_utf8_bytes_with_budget(
			CDSVG,
			budget(len(CDSVG) - 1),
			budget(10_000),
		)
	assert_input_error_shape(
		wrapper_error.value,
		origin="bytes",
		stage="bytes",
		limit=len(CDSVG) - 1,
		actual=None,
		observed_at_least=len(CDSVG),
	)

	with pytest.raises(ferrum_chem.DocumentInputError) as payload_error:
		ferrum_chem.DocumentSession.load_cdsvg_utf8_bytes_with_budget(
			CDSVG,
			budget(len(CDSVG)),
			budget(1),
		)
	assert payload_error.value.origin == "bytes"
	assert payload_error.value.stage == "cdsvg_payload"
	assert payload_error.value.limit == 1
	assert isinstance(payload_error.value.actual, int)
	assert payload_error.value.actual > payload_error.value.limit
	assert payload_error.value.observed_at_least is None


def test_file_admission_accepts_exact_string_and_rejects_directory_and_symlink(
	tmp_path: Path,
) -> None:
	source = tmp_path / "document.cdml"
	source.write_bytes(CDML)
	assert ferrum_chem.DocumentSession.load_file_with_budget(
		str(source), budget(),
	).snapshot().revision == 0

	with pytest.raises(TypeError):
		ferrum_chem.DocumentSession.load_file_with_budget(source, budget())
	with pytest.raises(ferrum_chem.DocumentInputError) as directory_error:
		ferrum_chem.DocumentSession.load_file_with_budget(str(tmp_path), budget())
	assert_input_error_shape(
		directory_error.value,
		origin="file",
		stage="source_policy",
		limit=None,
		actual=None,
		observed_at_least=None,
	)

	link = tmp_path / "document-link.cdml"
	link.symlink_to(source)
	with pytest.raises(ferrum_chem.DocumentInputError) as link_error:
		ferrum_chem.DocumentSession.load_file_with_budget(str(link), budget())
	assert_input_error_shape(
		link_error.value,
		origin="file",
		stage="source_policy",
		limit=None,
		actual=None,
		observed_at_least=None,
	)


def test_local_profile_prepares_one_worker_safe_session(
		tmp_path: Path,
		) -> None:
	"""A direct-CDML receipt transfers one authenticated session and origin."""
	source = tmp_path / "product-open.cdml"
	alias = tmp_path / "product-open-alias.cdml"
	source.write_bytes(CDML)
	alias.hardlink_to(source)
	handle = local_open_handle(".cdml")
	prepared = ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(str(source), handle)
	alias_prepared = ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(str(alias), handle)
	session, observation, origin, source_kind, _summary = prepared.take_admission_v2()
	_alias_session, _alias_observation, alias_origin, _alias_kind, _alias_summary = alias_prepared.take_admission_v2()
	assert session.snapshot().revision == 0 and not session.snapshot().is_dirty
	assert (
		observation.document.snapshot.digest == session.snapshot().digest
		and origin == alias_origin
		and source_kind == "cdml"
	)
	with pytest.raises(ferrum_chem.PreparedOperationConsumedError):
		prepared.take_admission_v2()


def test_generic_v2_sdf_open_preserves_two_records_and_refuses_suffix_mismatch(
		tmp_path: Path,
		) -> None:
	"""The catalog-owned SDF route admits one ordered new document only."""
	path = tmp_path / "records.sd"
	path.write_text(TWO_RECORD_SDF, encoding="utf-8")
	prepared = ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(
		str(path), local_open_handle(".sd"),
	)
	_session, _observation, _origin, source_kind, summary = prepared.take_admission_v2()
	assert source_kind == "interchange" and summary.imported_record_count == 2
	with pytest.raises(ferrum_chem.DocumentInputError):
		ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(
			str(path), local_open_handle(".cml"),
		)


def test_decoded_cdsvg_profile_prepares_canonical_payload_with_one_use_identity(
		tmp_path: Path,
		) -> None:
	"""A decoded SVG receipt retains only its admitted CDML session and source token."""
	source = tmp_path / "product-open.svg"
	alias = tmp_path / "product-open-alias.svg"
	source.write_bytes(CDSVG)
	alias.hardlink_to(source)
	handle = local_open_handle(".svg")
	prepared = ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(str(source), handle)
	alias_prepared = ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(str(alias), handle)
	session, observation, origin, source_kind, _summary = prepared.take_admission_v2()
	_alias_session, _alias_observation, alias_origin, _alias_kind, _alias_summary = alias_prepared.take_admission_v2()
	assert (
		session.snapshot().revision == 0
		and "<svg" not in session.snapshot().cdml
		and observation.document.snapshot.digest == session.snapshot().digest
		and origin == alias_origin
		and source_kind == "decoded_cdsvg"
	)
	with pytest.raises(ferrum_chem.PreparedOperationConsumedError):
		prepared.take_admission_v2()


@pytest.mark.parametrize(
	"source",
	(
		b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
		(
			b'<svg xmlns="http://www.w3.org/2000/svg">'
			b'<cdml xmlns="urn:ferrum:cdml" version="1.0"/>'
			b'<cdml xmlns="urn:ferrum:cdml" version="1.0"/>'
			b"</svg>"
		),
		b'<svg xmlns="http://www.w3.org/2000/svg"><cdml xmlns="urn:foreign:cdml" version="1.0"/></svg>',
	),
)
def test_decoded_cdsvg_profile_refuses_invalid_containers_before_receipt(
		tmp_path: Path, source: bytes,
		) -> None:
	"""The selected local SVG profile refuses invalid containers before UI handoff."""
	path = tmp_path / "rejected.svg"
	path.write_bytes(source)
	with pytest.raises(ferrum_chem.DocumentInputError):
		ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(
			str(path), local_open_handle(".svg"),
		)


def test_local_profile_rejects_symlink_before_preparing_a_session(tmp_path: Path) -> None:
	"""The named profile preserves the ordinary local-file source policy."""
	source = tmp_path / "product-open.cdml"
	source.write_bytes(CDML)
	link = tmp_path / "product-open-link.cdml"
	link.symlink_to(source)
	with pytest.raises(ferrum_chem.DocumentInputError) as link_error:
		ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(
			str(link), local_open_handle(".cdml"),
		)
	assert link_error.value.origin == "file" and link_error.value.stage == "source_policy"


def test_local_profile_maps_unpaired_surrogate_to_typed_path_error() -> None:
	"""Python text encoding failure cannot bypass the product input taxonomy."""
	invalid_path = "\ud800"
	with pytest.raises(ferrum_chem.DocumentInputError) as path_error:
		ferrum_chem.DocumentSession.prepare_local_document_open_file_v2(
			invalid_path, local_open_handle(".cdml"),
		)
	assert path_error.value.origin == "file" and path_error.value.stage == "path"


def test_maximum_usize_budget_is_a_typed_source_policy_failure() -> None:
	# This is not a deployment limit. It exercises the impossible sentinel configuration.
	maximum = (sys.maxsize * 2) + 1
	with pytest.raises(ferrum_chem.DocumentInputError) as failure:
		ferrum_chem.DocumentSession.load_utf8_bytes_with_budget(CDML, budget(maximum))
	assert_input_error_shape(
		failure.value,
		origin="bytes",
		stage="source_policy",
		limit=maximum,
		actual=None,
		observed_at_least=None,
	)
