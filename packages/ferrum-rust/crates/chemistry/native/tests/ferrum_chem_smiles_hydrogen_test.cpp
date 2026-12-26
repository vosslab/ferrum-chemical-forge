#include "ferrum_chem_adapter.h"

#include <cassert>
#include <cstdint>
#include <cstring>
#include <string_view>

namespace {

uint32_t u32_at(const ferrum_chem_owned_buffer &buffer, size_t offset) {
	assert(offset + sizeof(uint32_t) <= buffer.len);
	return static_cast<uint32_t>(buffer.data[offset]) |
		(static_cast<uint32_t>(buffer.data[offset + 1]) << 8U) |
		(static_cast<uint32_t>(buffer.data[offset + 2]) << 16U) |
		(static_cast<uint32_t>(buffer.data[offset + 3]) << 24U);
}

void expect_atom_count(std::string_view smiles, uint32_t expected_atom_count,
		uint32_t expected_last_map, bool retain_hydrogens) {
	ferrum_chem_owned_buffer response{nullptr, 0};
	const uint32_t call_status = retain_hydrogens
		? ferrum_chem_smiles_to_molecule_retain_hydrogens_v1(
			reinterpret_cast<const uint8_t *>(smiles.data()), smiles.size(), &response)
		: ferrum_chem_smiles_to_molecule_v1(
			reinterpret_cast<const uint8_t *>(smiles.data()), smiles.size(), &response);
	assert(call_status == FERRUM_CHEM_CALL_OK);
	assert(response.data != nullptr && response.len >= FERRUM_CHEM_MOLECULE_RESPONSE_HEADER_BYTES);
	assert(std::memcmp(response.data, "FCM1", 4) == 0);
	assert(u32_at(response, 8) == FERRUM_CHEM_RESULT_OK);
	assert(u32_at(response, 20) == expected_atom_count);
	const uint32_t detail_bytes = u32_at(response, 12);
	const uint32_t smiles_bytes = u32_at(response, 16);
	const size_t last_atom_offset = FERRUM_CHEM_MOLECULE_RESPONSE_HEADER_BYTES + detail_bytes +
		smiles_bytes + (expected_atom_count - 1U) * FERRUM_CHEM_MOLECULE_ATOM_BYTES;
	assert(u32_at(response, last_atom_offset + 16U) == expected_last_map);
	ferrum_chem_owned_buffer_free_v1(&response);
}

}  // namespace

int main() {
	constexpr std::string_view kMappedMethanol = "[CH3:1][O:2][H:3]";
	expect_atom_count(kMappedMethanol, 2, 2, false);
	expect_atom_count(kMappedMethanol, 3, 3, true);
}
