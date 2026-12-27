#include "ferrum_chem_adapter.h"
#include "ferrum_chem_complete_graph.h"
#include "ferrum_chem_text_response.h"

#include <GraphMol/RWMol.h>
#include <GraphMol/SmilesParse/SmartsWrite.h>

#include <exception>
#include <new>
#include <string>

extern "C" uint32_t ferrum_chem_molecule_to_smarts_v1(
		const uint8_t *request, uint64_t request_len,
		ferrum_chem_owned_buffer *response) noexcept {
	if (response == nullptr) {
		return FERRUM_CHEM_CALL_INVALID_ARGUMENT;
	}
	response->data = nullptr;
	response->len = 0;
	try {
		RDKit::RWMol molecule;
		std::string error;
		if (!ferrum_chem::parse_complete_graph(request, request_len, &molecule, &error)) {
			return ferrum_chem::emit_text_response(
				FERRUM_CHEM_RESULT_MALFORMED_REQUEST, error, "", response);
		}
		const std::string smarts = RDKit::MolToSmarts(molecule, true, -1);
		if (smarts.empty()) {
			return ferrum_chem::emit_text_response(FERRUM_CHEM_RESULT_INVALID_MOLECULE,
				"RDKit could not generate SMARTS for this molecule", "", response);
		}
		return ferrum_chem::emit_text_response(FERRUM_CHEM_RESULT_OK, "", smarts, response);
	} catch (const std::bad_alloc &) {
		return FERRUM_CHEM_CALL_ALLOCATION_FAILURE;
	} catch (const std::exception &error) {
		return ferrum_chem::emit_text_response(
			FERRUM_CHEM_RESULT_INVALID_MOLECULE, error.what(), "", response);
	} catch (...) {
		return ferrum_chem::emit_text_response(
			FERRUM_CHEM_RESULT_INTERNAL_FAILURE, "unknown native failure", "", response);
	}
}
