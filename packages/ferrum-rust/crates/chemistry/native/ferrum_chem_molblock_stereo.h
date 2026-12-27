#ifndef FERRUM_CHEM_MOLBLOCK_STEREO_H
#define FERRUM_CHEM_MOLBLOCK_STEREO_H

#include <GraphMol/Chirality.h>
#include <GraphMol/RWMol.h>

namespace ferrum_chem {

inline void mark_unassigned_potential_double_bonds_as_unknown(RDKit::RWMol &molecule) {
	for (const RDKit::Chirality::StereoInfo &stereo :
			RDKit::Chirality::findPotentialStereo(molecule)) {
		if (stereo.type == RDKit::Chirality::StereoType::Bond_Double &&
			stereo.specified == RDKit::Chirality::StereoSpecified::Unspecified) {
			molecule.getBondWithIdx(stereo.centeredOn)->setStereo(RDKit::Bond::STEREOANY);
		}
	}
}

}  // namespace ferrum_chem

#endif
