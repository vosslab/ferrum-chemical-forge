"""Molecule Report receipt validation and projection."""

import dataclasses
import math

# local repo modules
import ferrum_qt.ferrum.molecule_report_identifier_contract
import ferrum_qt.ferrum.molecule_report_stereo_contract


_FINDING_SEVERITIES = {"info", "warning", "error"}
_FINDING_RECOVERIES = {
	"none",
	"inspect_structure",
	"correct_chemical_facts",
	"choose_supported_representation",
	"materialize_compact_group",
	"reduce_selection",
	"retry_with_chemistry_runtime",
}
_FINDING_SUBJECTS = {"atom", "vertex", "bond"}
_NEUTRAL_BOND_CAPACITY = {"within_capacity", "exceeds_capacity", "not_checked"}
_AGGREGATE_OMISSION_REASONS = {
	"fewer_than_two_selected", "incomplete_record_composition",
}


#============================================
@dataclasses.dataclass(frozen=True, slots=True)
class FerrumNativeMoleculeReportFailure:
	"""Safe typed terminal refusal delivered back to the Qt event loop."""

	message: str
	category: str | None = None
	recovery: str | None = None


#============================================
#============================================
def _finite_number(value: object) -> bool:
	"""Require JSON numeric facts that the Qt formatter can present safely."""
	return type(value) in {int, float} and type(value) is not bool and math.isfinite(value)


#============================================
def _valid_element_count(element: object) -> bool:
	"""Validate one authored element count before it reaches a report formatter."""
	return (
		type(element) is dict and set(element) == {"symbol", "atom_count"}
		and type(element.get("symbol")) is str and bool(element["symbol"])
		and type(element.get("atom_count")) is int and element["atom_count"] >= 0
	)


#============================================
def _valid_composition_element(element: object) -> bool:
	"""Validate one isotope-aware complete-composition contribution."""
	return (
		type(element) is dict
		and {"symbol", "atom_count", "average_mass_contribution_da", "mass_percentage"} <= set(element)
		and set(element) <= {
			"symbol", "isotope", "atom_count", "average_mass_contribution_da", "mass_percentage",
		}
		and type(element.get("symbol")) is str and bool(element["symbol"])
		and (element.get("isotope") is None or (
			type(element["isotope"]) is int and 0 < element["isotope"] <= 65535
		))
		and type(element.get("atom_count")) is int and element["atom_count"] >= 0
		and _finite_number(element.get("average_mass_contribution_da"))
		and element["average_mass_contribution_da"] >= 0.0
		and _finite_number(element.get("mass_percentage"))
		and 0.0 <= element["mass_percentage"] <= 100.0
	)


#============================================
def _valid_composition(composition: object) -> bool:
	"""Validate one complete composition and its directly consumed numeric facts."""
	if type(composition) is not dict or set(composition) != {
		"formula", "net_formal_charge", "average_molecular_weight_da",
		"monoisotopic_mass_da", "elements",
	}:
		return False
	return (
		type(composition["formula"]) is str and bool(composition["formula"])
		and type(composition["net_formal_charge"]) is int
		and _finite_number(composition["average_molecular_weight_da"])
		and composition["average_molecular_weight_da"] >= 0.0
		and _finite_number(composition["monoisotopic_mass_da"])
		and composition["monoisotopic_mass_da"] >= 0.0
		and type(composition["elements"]) is list
		and all(_valid_composition_element(element) for element in composition["elements"])
	)


#============================================
def _valid_finding_location(location: object) -> bool:
	"""Recognize only the closed location grammar supplied by the public receipt."""
	if type(location) is not dict:
		return False
	kind = location.get("kind")
	if kind == "root":
		return set(location) == {"kind"}
	if kind in _FINDING_SUBJECTS:
		return set(location) == {"kind", "identifier"} and type(location.get("identifier")) is str
	if kind == "unaddressable":
		return set(location) == {"kind", "subject"} and location.get("subject") in _FINDING_SUBJECTS
	return False


#============================================
def _valid_finding(finding: object) -> bool:
	"""Recognize one complete canonical diagnostic finding at the protocol boundary."""
	if (
		type(finding) is not dict
		or not {"severity", "code", "recovery", "location"} <= set(finding)
		or not set(finding) <= {"severity", "code", "recovery", "location", "detail"}
	):
		return False
	return (
		finding.get("severity") in _FINDING_SEVERITIES
		and type(finding.get("code")) is str
		and finding.get("recovery") in _FINDING_RECOVERIES
		and _valid_finding_location(finding.get("location"))
		and (finding.get("detail") is None or (
			type(finding.get("detail")) is str and len(finding["detail"]) <= 4096
		))
	)


#============================================
def _valid_aggregate(aggregate: object) -> bool:
	"""Recognize the tagged aggregate outcome without replacing a Rust decision."""
	if type(aggregate) is not dict:
		return False
	if aggregate.get("kind") == "complete":
		return set(aggregate) == {"kind", "composition"} and _valid_composition(
			aggregate.get("composition"),
		)
	if aggregate.get("kind") == "omitted":
		return (
			set(aggregate) == {"kind", "reason", "recovery"}
			and aggregate.get("reason") in _AGGREGATE_OMISSION_REASONS
			and aggregate.get("recovery") in _FINDING_RECOVERIES
		)
	return False


#============================================
def _valid_record(record: object) -> bool:
	"""Validate one selected direct-root record supplied by the public response."""
	if (
		type(record) is not dict
		or not {
			"molecule_id", "document_paint_order", "atom_count", "bond_count",
			"authored_elements", "neutral_bond_capacity", "stereo_semantics", "stereo_depiction", "identifiers",
			"findings",
		} <= set(record)
		or not set(record) <= {
			"molecule_id", "document_paint_order", "authored_name", "atom_count",
			"bond_count", "authored_charge", "authored_elements", "composition",
			"neutral_bond_capacity", "stereo_semantics", "stereo_depiction", "identifiers", "findings",
		}
	):
		return False
	return (
		type(record["molecule_id"]) is str and bool(record["molecule_id"])
		and type(record["document_paint_order"]) is int and record["document_paint_order"] >= 0
		and (record["authored_name"] is None or type(record["authored_name"]) is str)
		and type(record["atom_count"]) is int and record["atom_count"] >= 0
		and type(record["bond_count"]) is int and record["bond_count"] >= 0
		and (record["authored_charge"] is None or type(record["authored_charge"]) is int)
		and type(record["authored_elements"]) is list
		and all(_valid_element_count(element) for element in record["authored_elements"])
		and (record["composition"] is None or _valid_composition(record["composition"]))
		and (record["stereo_semantics"] is None or (
			ferrum_qt.ferrum.molecule_report_stereo_contract.valid_stereo_semantics(
				record["stereo_semantics"],
			)
		))
		and (record["stereo_depiction"] is None or (
			ferrum_qt.ferrum.molecule_report_stereo_contract.valid_stereo_depiction(
				record["stereo_depiction"],
			)
		))
		and ferrum_qt.ferrum.molecule_report_identifier_contract.valid_identifiers(
			record["identifiers"],
		)
		and record["neutral_bond_capacity"] in _NEUTRAL_BOND_CAPACITY
		and type(record["findings"]) is list
		and all(_valid_finding(finding) for finding in record["findings"])
	)


#============================================
def _presentation_composition(composition: dict) -> dict:
	"""Supply explicit Qt defaults for schema-optional composition fields."""
	return {
		**composition,
		"elements": [{"isotope": None, **element} for element in composition["elements"]],
	}


#============================================
def _presentation_record(record: dict) -> dict:
	"""Supply explicit Qt defaults for schema-optional record fields."""
	composition = record.get("composition")
	return {
		"authored_name": None,
		"authored_charge": None,
		**record,
		"composition": None if composition is None else _presentation_composition(composition),
		"findings": [{"detail": None, **finding} for finding in record["findings"]],
	}


#============================================
def _presentation_report(report: dict) -> dict:
	"""Supply only schema-defined presentation defaults to an authenticated receipt."""
	aggregate = report["aggregate"]
	if aggregate["kind"] == "complete":
		aggregate = {**aggregate, "composition": _presentation_composition(aggregate["composition"])}
	return {
		**report,
		"records": [_presentation_record(record) for record in report["records"]],
		"aggregate": aggregate,
	}


#============================================
def decode_molecule_report_refusal(response: object) -> FerrumNativeMoleculeReportFailure | None:
	"""Classify the report operation's typed error envelope by stable facts only."""
	if type(response) is not dict or response.get("schema") != "ferrum-operation-error-v1":
		return None
	error = response.get("error")
	if type(error) is not dict or type(error.get("category")) is not str:
		return None
	if error.get("operation") not in {None, "document.molecule.report.v1"}:
		return None
	category = error["category"]
	resource = error.get("resource_limit")
	if category == "resource_limit" and type(resource) is dict and resource == {
		"reason": "response_size_exceeded", "recovery": "reduce_requested_result",
	}:
		return FerrumNativeMoleculeReportFailure(
			"Molecule Report is too large. Reduce the selected molecules and run it again.",
			category, "reduce_requested_result",
		)
	if category == "chemistry_unavailable":
		return FerrumNativeMoleculeReportFailure(
			"Chemistry is temporarily unavailable. Retry Molecule Report when Ferrum chemistry is ready.",
			category, "retry_with_chemistry_runtime",
		)
	if category in {"stale_document", "document_admission_failed", "document_invalid"}:
		return FerrumNativeMoleculeReportFailure(
			"Ferrum could not use this document snapshot. Reload the document, then run Molecule Report again.",
			category, "reload_and_rerun",
		)
	return FerrumNativeMoleculeReportFailure(
		"Ferrum could not prepare Molecule Report. Run it again from the current document.",
		category, "rerun",
	)


valid_aggregate = _valid_aggregate
valid_record = _valid_record
presentation_report = _presentation_report


#============================================
def report_from_intent(intent: object, response: object) -> dict | None:
	"""Decode and authenticate a response against one controller-owned frozen intent."""
	if (
		type(response) is not dict
		or set(response) != {"schema", "request_id", "outcome"}
		or response.get("schema") != "ferrum-operation-response-v1"
		or response.get("request_id") != "qt-molecule-report"
	):
		return None
	outcome = response.get("outcome")
	if type(outcome) is not dict or set(outcome) != {"kind", "report"} or (
		outcome.get("kind") != "document.molecule.report.v1"
	):
		return None
	report = outcome.get("report")
	if (
		type(report) is not dict
		or set(report) != {"schema", "source_revision", "source_digest_hex", "records", "aggregate"}
		or report.get("schema") != "ferrum-document-molecule-report-v1"
		or type(report.get("source_revision")) is not int
		or report["source_revision"] != intent.revision
		or type(report.get("source_digest_hex")) is not str
		or report["source_digest_hex"] != intent.digest
		or type(report.get("records")) is not list
		or len(report["records"]) != len(intent.addresses)
		or not valid_aggregate(report.get("aggregate"))
	):
		return None
	captured_addresses = {address.molecule_id: address for address in intent.addresses}
	if len(captured_addresses) != len(intent.addresses):
		return None
	records_by_molecule_id = {}
	last_document_paint_order = -1
	for record in report["records"]:
		if not valid_record(record):
			return None
		molecule_id = record["molecule_id"]
		if (
			molecule_id not in captured_addresses
			or molecule_id in records_by_molecule_id
			or record["document_paint_order"] <= last_document_paint_order
		):
			return None
		records_by_molecule_id[molecule_id] = record
		last_document_paint_order = record["document_paint_order"]
	if set(records_by_molecule_id) != set(captured_addresses):
		return None
	return presentation_report(report)
