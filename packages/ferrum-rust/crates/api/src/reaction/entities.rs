//! Fold labeled groups only at the boundary between the graph and the drawing.

use std::collections::{BTreeMap, BTreeSet};

use ferrum_render::{AtomLabelFacts, ReactionEntityAttachment, ReactionScene};

use super::{
    ArrowSource, ArrowTarget, AtomId, BondRef, Highlight, PreparedReaction, ReactionEntity,
    ReactionError, ReactionFrame, sample_reaction, scene::scene_from_frame,
};

/// A detached frame has no preferred side. Conflicting attached poses keep
/// the centered label across the whole clip, including between sample times.
pub(super) fn assign_attachments(plan: &mut PreparedReaction) -> Result<(), ReactionError> {
    let mut selected: BTreeMap<_, Option<ReactionEntityAttachment>> = plan
        .input
        .entities
        .iter()
        .filter(|entity| entity.label.len() > 1)
        .map(|entity| (entity.anchor.0.clone(), None))
        .collect();
    if selected.is_empty() {
        return Ok(());
    }
    for at_ms in plan.sample_times_ms() {
        let scene = scene_from_frame(&sample_reaction(plan, at_ms)?)?;
        for atom in &scene.atoms {
            if let Some(chosen) = selected.get_mut(&atom.id)
                && let Some(preferred) = scene.preferred_entity_attachment(atom)
            {
                *chosen = Some(match *chosen {
                    Some(prior) if prior != preferred => ReactionEntityAttachment::Center,
                    _ => preferred,
                });
            }
        }
    }
    for frame in &mut plan.endpoints {
        for atom in &mut frame.atoms {
            atom.entity_attachment = selected
                .get(atom.id.as_str())
                .map(|choice| choice.unwrap_or_default());
        }
    }
    Ok(())
}

/// A label occupies its anchor. A bond to any other member would have no
/// visible endpoint, so check every chemical state, including imported frames.
pub(super) fn validate(
    frame: &ReactionFrame,
    entities: &[ReactionEntity],
) -> Result<(), ReactionError> {
    let atoms: BTreeSet<_> = frame.atoms.iter().map(|atom| &atom.id).collect();
    let mut owners = BTreeMap::new();
    for entity in entities {
        if !AtomLabelFacts::is_entity_label(&entity.label) {
            return Err(ReactionError::Invalid(format!(
                "entity at {} needs a label of 1 to 12 ASCII letters, digits or hyphens starting with a letter",
                entity.anchor
            )));
        }
        for id in std::iter::once(&entity.anchor).chain(&entity.members) {
            if !atoms.contains(id) {
                return Err(ReactionError::Invalid(format!("unknown entity atom {id}")));
            }
            if owners.insert(id, &entity.anchor).is_some() {
                return Err(ReactionError::Invalid(format!("repeated entity atom {id}")));
            }
        }
    }
    let mut neighbors = BTreeMap::<_, Vec<_>>::new();
    for edge in &frame.bonds {
        let (a, b) = (&edge.bond.a, &edge.bond.b);
        if owners.get(a) == owners.get(b) {
            if owners.contains_key(a) {
                neighbors.entry(a).or_default().push(b);
                neighbors.entry(b).or_default().push(a);
            }
        } else {
            for id in [a, b] {
                if let Some(anchor) = owners.get(id)
                    && *anchor != id
                {
                    return Err(ReactionError::Invalid(format!(
                        "external bond at {id} must attach to entity anchor {anchor}"
                    )));
                }
            }
        }
    }
    for entity in entities {
        let mut pending = vec![&entity.anchor];
        let mut visited = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if visited.insert(id)
                && let Some(adjacent) = neighbors.get(id)
            {
                pending.extend(adjacent);
            }
        }
        if visited.len() != 1 + entity.members.len() {
            return Err(ReactionError::Invalid(format!(
                "entity at {} must be connected",
                entity.anchor
            )));
        }
    }
    Ok(())
}

pub(super) fn project(
    frame: &ReactionFrame,
    scene: &mut ReactionScene,
) -> Result<(), ReactionError> {
    if frame.entities.is_empty() {
        return Ok(());
    }
    validate(frame, &frame.entities)?;
    let hidden: BTreeSet<_> = frame
        .entities
        .iter()
        .flat_map(|entity| entity.members.iter().map(AtomId::as_str))
        .collect();
    let invisible = |id: &AtomId| hidden.contains(id.as_str());
    let internal = |bond: &BondRef| invisible(&bond.a) || invisible(&bond.b);
    for highlight in &frame.highlights {
        let obscured = match highlight {
            Highlight::Atom { atom, .. } | Highlight::Region { atom, .. } => invisible(atom),
            Highlight::Bond { bond, .. } => internal(bond),
        };
        if obscured {
            return Err(ReactionError::Invalid(
                "highlight refers to a hidden entity member".into(),
            ));
        }
    }
    for arrow in &frame.arrows {
        let source = match &arrow.from {
            ArrowSource::Atom { atom, .. } => invisible(atom),
            ArrowSource::Bond { bond } => internal(bond),
        };
        let target = match &arrow.to {
            ArrowTarget::Atom { atom } => invisible(atom),
            ArrowTarget::Bond { bond } | ArrowTarget::FormingBond { bond } => internal(bond),
        };
        if source || target {
            return Err(ReactionError::Invalid(
                "arrow refers to a hidden entity member".into(),
            ));
        }
    }
    let indices: BTreeMap<_, _> = frame
        .atoms
        .iter()
        .enumerate()
        .map(|(index, atom)| (&atom.id, index))
        .collect();
    for entity in &frame.entities {
        let atom = &mut scene.atoms[indices[&entity.anchor]];
        let charge: i64 = std::iter::once(&entity.anchor)
            .chain(&entity.members)
            .map(|id| i64::from(frame.atoms[indices[id]].charge))
            .sum();
        atom.entity = Some(entity.label.clone());
        // Owned frames produced before attachment was recorded use a centered label.
        atom.entity_attachment = Some(atom.entity_attachment.unwrap_or_default());
        atom.formal_charge = i8::try_from(charge).map_err(|_| {
            ReactionError::Invalid(format!(
                "entity charge at {} is outside renderer range",
                entity.anchor
            ))
        })?;
        atom.skeletal = false;
        atom.explicit_hydrogens = 0;
        atom.hydrogen_side = None;
        atom.isotope_mass_number = None;
    }
    scene
        .atoms
        .retain(|atom| !hidden.contains(atom.id.as_str()));
    scene.bonds.retain(|bond| {
        !hidden.contains(bond.first.as_str()) && !hidden.contains(bond.second.as_str())
    });
    scene.highlights.retain(|highlight| {
        !matches!(highlight,
            ferrum_render::ReactionSceneHighlight::Accent { first, second, .. }
                if hidden.contains(first.as_str()) || hidden.contains(second.as_str())
        )
    });
    Ok(())
}
