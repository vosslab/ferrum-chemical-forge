//! Finite neutral capacity admission for one ordinary incoming attachment.

/// The closed V1 exterior attachment profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrdinaryAttachmentProfileV1 {
    /// One ordinary, non-aromatic single bond.
    NormalSingle,
}

impl OrdinaryAttachmentProfileV1 {
    const fn demand(self) -> u16 {
        match self {
            Self::NormalSingle => 1,
        }
    }
}

/// Chemical order of one existing incident bond.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrdinaryAttachmentBondOrderV1 {
    /// An existing order-one bond occupies one unit of neutral capacity.
    Single,
    /// An existing order-two bond occupies two units of neutral capacity.
    Double,
    /// An existing order-three bond occupies three units of neutral capacity.
    Triple,
    /// An aromatic bond requires a capacity model outside this profile.
    Aromatic,
    /// A bond whose order cannot be used in ordinary capacity arithmetic.
    Unsupported,
}

impl OrdinaryAttachmentBondOrderV1 {
    const fn demand(self) -> Result<u16, OrdinaryAttachmentCapacityReasonV1> {
        match self {
            Self::Single => Ok(1),
            Self::Double => Ok(2),
            Self::Triple => Ok(3),
            Self::Aromatic => Err(OrdinaryAttachmentCapacityReasonV1::AromaticBond),
            Self::Unsupported => Err(OrdinaryAttachmentCapacityReasonV1::UnsupportedBondOrder),
        }
    }
}

/// Source-format-free anchor facts for capacity arithmetic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OrdinaryAttachmentAnchorV1<'a> {
    /// Case-sensitive canonical element symbol of the proposed anchor.
    pub element: &'a str,
    /// Authored formal charge, with absence treated as neutral for this profile.
    pub formal_charge: Option<i32>,
    /// Hydrogens specified on the atom, in addition to its incident bonds.
    pub explicit_hydrogens: Option<u16>,
    /// An explicit valence override, whose presence excludes ordinary capacity.
    pub authored_valence: Option<u16>,
    /// An authored spin multiplicity, whose presence excludes ordinary capacity.
    pub multiplicity: Option<u16>,
    /// Authored free-site count, whose presence excludes ordinary capacity.
    pub free_sites: Option<u16>,
    /// One order per existing incident bond counted toward demand.
    pub incident_bond_orders: &'a [OrdinaryAttachmentBondOrderV1],
}

/// Stable causes for an unavailable ordinary attachment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrdinaryAttachmentCapacityReasonV1 {
    /// The proposed anchor is outside the neutral H, C, N, and O capacity table.
    ElementOutsideProfile,
    /// The proposed anchor has a nonzero formal charge.
    ChargeOutsideProfile,
    /// The atom carries an explicit valence or free-site fact.
    AuthoredCapacityOverride,
    /// The atom carries an authored multiplicity fact.
    RadicalOrMultiplicity,
    /// An existing bond has aromatic order.
    AromaticBond,
    /// An existing bond lacks a usable ordinary order.
    UnsupportedBondOrder,
    /// The cumulative bond demand and hydrogen count exceed the arithmetic range.
    DemandOverflow,
    /// The added bond would raise total demand above the neutral element capacity.
    ExceedsCapacity,
}

/// Stable next action paired with an unavailable reason.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrdinaryAttachmentCapacityRecoveryV1 {
    /// Select an anchor with enough ordinary capacity.
    ChooseAnotherAtom,
    /// Use a neutral anchor structure whose element and bonds fall within the profile.
    UseSupportedOrdinaryStructure,
    /// Revise the authored valence, free-site, or multiplicity fact before trying again.
    RemoveOrChangeAuthoredCapacityFact,
}

/// Auditable proof that exactly one profile bond fits at the anchor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OrdinaryAttachmentCapacityAdmissionV1 {
    profile: OrdinaryAttachmentProfileV1,
    existing_demand: u16,
    added_demand: u16,
    resulting_demand: u16,
    capacity: u16,
}

impl OrdinaryAttachmentCapacityAdmissionV1 {
    /// Return the exterior bond profile that was admitted.
    #[must_use]
    pub const fn profile(&self) -> OrdinaryAttachmentProfileV1 {
        self.profile
    }
    /// Return the sum of incident bond orders and authored hydrogen count.
    #[must_use]
    pub const fn existing_demand(&self) -> u16 {
        self.existing_demand
    }
    /// Return the order contribution from the proposed exterior bond.
    #[must_use]
    pub const fn added_demand(&self) -> u16 {
        self.added_demand
    }
    /// Return the total demand if the proposed bond is added.
    #[must_use]
    pub const fn resulting_demand(&self) -> u16 {
        self.resulting_demand
    }
    /// Return the fixed neutral capacity for the anchor's element.
    #[must_use]
    pub const fn capacity(&self) -> u16 {
        self.capacity
    }
}

/// The complete result of neutral ordinary capacity admission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrdinaryAttachmentCapacityOutcomeV1 {
    /// The proposed bond fits within the anchor's ordinary capacity.
    Admitted(OrdinaryAttachmentCapacityAdmissionV1),
    /// The profile cannot admit this attachment.
    Unavailable {
        /// Cause of the refusal.
        reason: OrdinaryAttachmentCapacityReasonV1,
        /// Suggested action for the refusal category.
        recovery: OrdinaryAttachmentCapacityRecoveryV1,
    },
}

/// Evaluate a finite neutral H/C/N/O attachment slot without mutation or allocation.
#[must_use]
pub fn admit_ordinary_attachment_capacity_v1(
    profile: OrdinaryAttachmentProfileV1,
    anchor: OrdinaryAttachmentAnchorV1<'_>,
) -> OrdinaryAttachmentCapacityOutcomeV1 {
    let capacity = match neutral_capacity(anchor.element) {
        Some(value) => value,
        None => return unavailable(OrdinaryAttachmentCapacityReasonV1::ElementOutsideProfile),
    };
    if anchor.formal_charge.is_some_and(|charge| charge != 0) {
        return unavailable(OrdinaryAttachmentCapacityReasonV1::ChargeOutsideProfile);
    }
    if anchor.authored_valence.is_some() || anchor.free_sites.is_some() {
        return unavailable(OrdinaryAttachmentCapacityReasonV1::AuthoredCapacityOverride);
    }
    if anchor.multiplicity.is_some() {
        return unavailable(OrdinaryAttachmentCapacityReasonV1::RadicalOrMultiplicity);
    }
    let mut existing_demand = anchor.explicit_hydrogens.unwrap_or(0);
    for order in anchor.incident_bond_orders {
        let Ok(demand) = order.demand() else {
            return unavailable(order.demand().expect_err("known unavailable order"));
        };
        let Some(total) = existing_demand.checked_add(demand) else {
            return unavailable(OrdinaryAttachmentCapacityReasonV1::DemandOverflow);
        };
        existing_demand = total;
    }
    let added_demand = profile.demand();
    let Some(resulting_demand) = existing_demand.checked_add(added_demand) else {
        return unavailable(OrdinaryAttachmentCapacityReasonV1::DemandOverflow);
    };
    if resulting_demand > capacity {
        return unavailable(OrdinaryAttachmentCapacityReasonV1::ExceedsCapacity);
    }
    OrdinaryAttachmentCapacityOutcomeV1::Admitted(OrdinaryAttachmentCapacityAdmissionV1 {
        profile,
        existing_demand,
        added_demand,
        resulting_demand,
        capacity,
    })
}

fn neutral_capacity(element: &str) -> Option<u16> {
    match element {
        "H" => Some(1),
        "C" => Some(4),
        "N" => Some(3),
        "O" => Some(2),
        _ => None,
    }
}

const fn unavailable(
    reason: OrdinaryAttachmentCapacityReasonV1,
) -> OrdinaryAttachmentCapacityOutcomeV1 {
    let recovery = match reason {
        OrdinaryAttachmentCapacityReasonV1::AuthoredCapacityOverride
        | OrdinaryAttachmentCapacityReasonV1::RadicalOrMultiplicity => {
            OrdinaryAttachmentCapacityRecoveryV1::RemoveOrChangeAuthoredCapacityFact
        }
        OrdinaryAttachmentCapacityReasonV1::ExceedsCapacity => {
            OrdinaryAttachmentCapacityRecoveryV1::ChooseAnotherAtom
        }
        OrdinaryAttachmentCapacityReasonV1::ElementOutsideProfile
        | OrdinaryAttachmentCapacityReasonV1::ChargeOutsideProfile
        | OrdinaryAttachmentCapacityReasonV1::AromaticBond
        | OrdinaryAttachmentCapacityReasonV1::UnsupportedBondOrder
        | OrdinaryAttachmentCapacityReasonV1::DemandOverflow => {
            OrdinaryAttachmentCapacityRecoveryV1::UseSupportedOrdinaryStructure
        }
    };
    OrdinaryAttachmentCapacityOutcomeV1::Unavailable { reason, recovery }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor<'a>(
        element: &'a str,
        hydrogens: Option<u16>,
        orders: &'a [OrdinaryAttachmentBondOrderV1],
    ) -> OrdinaryAttachmentAnchorV1<'a> {
        OrdinaryAttachmentAnchorV1 {
            element,
            formal_charge: None,
            explicit_hydrogens: hydrogens,
            authored_valence: None,
            multiplicity: None,
            free_sites: None,
            incident_bond_orders: orders,
        }
    }

    #[test]
    fn ordinary_carbon_and_oxygen_slots_admit_exact_neutral_demand() {
        let carbon = admit_ordinary_attachment_capacity_v1(
            OrdinaryAttachmentProfileV1::NormalSingle,
            anchor("C", Some(1), &[OrdinaryAttachmentBondOrderV1::Double]),
        );
        let oxygen = admit_ordinary_attachment_capacity_v1(
            OrdinaryAttachmentProfileV1::NormalSingle,
            anchor("O", None, &[OrdinaryAttachmentBondOrderV1::Single]),
        );
        assert!(matches!(
            carbon,
            OrdinaryAttachmentCapacityOutcomeV1::Admitted(admission)
                if admission.existing_demand() == 3 && admission.resulting_demand() == 4
        ));
        assert!(matches!(
            oxygen,
            OrdinaryAttachmentCapacityOutcomeV1::Admitted(admission)
                if admission.capacity() == 2 && admission.resulting_demand() == 2
        ));
    }

    #[test]
    fn saturated_or_outside_profile_anchor_returns_closed_unavailability() {
        let saturated = admit_ordinary_attachment_capacity_v1(
            OrdinaryAttachmentProfileV1::NormalSingle,
            anchor("C", Some(4), &[]),
        );
        let aromatic = admit_ordinary_attachment_capacity_v1(
            OrdinaryAttachmentProfileV1::NormalSingle,
            anchor("C", None, &[OrdinaryAttachmentBondOrderV1::Aromatic]),
        );
        assert!(matches!(
            saturated,
            OrdinaryAttachmentCapacityOutcomeV1::Unavailable {
                reason: OrdinaryAttachmentCapacityReasonV1::ExceedsCapacity,
                recovery: OrdinaryAttachmentCapacityRecoveryV1::ChooseAnotherAtom,
            }
        ));
        assert!(matches!(
            aromatic,
            OrdinaryAttachmentCapacityOutcomeV1::Unavailable {
                reason: OrdinaryAttachmentCapacityReasonV1::AromaticBond,
                ..
            }
        ));
    }
}
