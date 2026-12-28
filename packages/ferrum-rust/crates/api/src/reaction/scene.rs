//! Lower one owned reaction frame into Ferrum's native reaction scene.

use std::collections::{BTreeMap, BTreeSet};

use ferrum_render::{
    AtomMarkRenderFacts, AtomMarkRenderKind, DocumentRenderPlanV1, PositiveFinite, ReactionAccent,
    ReactionBlast, ReactionBondStyle, ReactionBondTransition, ReactionHydrogenSide, ReactionScene,
    ReactionSceneArrow, ReactionSceneAtom, ReactionSceneBond, ReactionSceneHighlight,
    ReactionSceneMoleculeName, RenderPaintV3, RenderPoint, Rgb24, render_reaction_scene,
};

use super::arrows::resolve_frame_arrows;
use super::engine::{admitted_color, validate_render_frame};
use super::error::render_error;
use super::{
    AccentPhase, BlastStyle, BondTransition, FrameAtom, FrameMark, HaworthEdge, Highlight,
    HydrogenSide, Point, ReactionError, ReactionFrame,
};

const ELECTRON_ARROW_COLOR: &str = "243d76";

/// Validate a frame and lower it to the native document render plan.
pub(super) fn render_plan(frame: &ReactionFrame) -> Result<DocumentRenderPlanV1, ReactionError> {
    validate_render_frame(frame)
        .and_then(|()| scene_from_frame(frame))
        .and_then(|scene| render_reaction_scene(&scene).map_err(render_error))
        .map_err(|error| {
            let detail = match error {
                ReactionError::Render(detail) | ReactionError::Invalid(detail) => detail,
                error => error.to_string(),
            };
            render_error(format!("frame at {} ms: {detail}", frame.at_ms))
        })
}

/// Translate owned reaction facts into renderer-owned geometry inputs.
pub(super) fn scene_from_frame(frame: &ReactionFrame) -> Result<ReactionScene, ReactionError> {
    let mut ring: BTreeSet<_> = frame
        .bonds
        .iter()
        .filter(|bond| bond.haworth.is_some())
        .flat_map(|bond| [&bond.bond.a, &bond.bond.b])
        .collect();
    // A newly revealed carbonyl needs an explicit carbon. Its two parallel
    // strokes would otherwise straddle an empty skeletal vertex.
    for bond in frame.bonds.iter().filter(|bond| bond.order > 1) {
        ring.remove(&bond.bond.a);
        ring.remove(&bond.bond.b);
    }
    let atoms = frame
        .atoms
        .iter()
        .map(|atom| scene_atom(atom, ring.contains(&atom.id)))
        .collect::<Result<_, _>>()?;
    let transitions = transition_map(&frame.transitions)?;
    let mut bonds = frame
        .bonds
        .iter()
        .map(|bond| {
            let key = bond.bond.key();
            Ok(ReactionSceneBond {
                first: bond.bond.a.0.clone(),
                second: bond.bond.b.0.clone(),
                order: bond.order,
                style: match bond.haworth {
                    Some(HaworthEdge::FrontWedge) => Some(ReactionBondStyle::HaworthFrontWedge),
                    Some(HaworthEdge::FrontStroke) => Some(ReactionBondStyle::HaworthFrontStroke),
                    Some(HaworthEdge::Back) | None => None,
                },
                transition: transitions
                    .get(&key)
                    .copied()
                    .map(reaction_transition)
                    .transpose()?,
            })
        })
        .collect::<Result<Vec<ReactionSceneBond>, ReactionError>>()?;
    if transitions.len()
        != bonds
            .iter()
            .filter(|bond| bond.transition.is_some())
            .count()
    {
        return Err(render_error(
            "a transient bond must be present in its sampled chemical frame",
        ));
    }
    super::stereo::project(frame, &mut bonds)?;
    let mut highlights = frame
        .highlights
        .iter()
        .map(|highlight| match highlight {
            Highlight::Region {
                atom,
                offsets,
                color,
            } => Ok(ReactionSceneHighlight::Region {
                atom_id: atom.0.clone(),
                offsets: offsets.clone(),
                color: scene_color(color, "region highlight color")?,
            }),
            Highlight::Atom { atom, color } => Ok(ReactionSceneHighlight::Atom {
                atom_id: atom.0.clone(),
                color: scene_color(color, "atom highlight color")?,
            }),
            Highlight::Bond { bond, color } => Ok(ReactionSceneHighlight::Bond {
                first: bond.a.0.clone(),
                second: bond.b.0.clone(),
                color: scene_color(color, "bond highlight color")?,
            }),
        })
        .collect::<Result<Vec<_>, ReactionError>>()?;
    highlights.extend(
        frame
            .accents
            .iter()
            .map(|accent| ReactionSceneHighlight::Accent {
                first: accent.bond.a.0.clone(),
                second: accent.bond.b.0.clone(),
                phase: match accent.phase {
                    AccentPhase::Burst => ReactionAccent::Burst(accent.progress),
                    AccentPhase::Gather => ReactionAccent::Gather(accent.progress),
                    AccentPhase::Snap => ReactionAccent::Snap(accent.progress),
                },
                blast: match accent.blast {
                    BlastStyle::Burst => ReactionBlast::Burst,
                    BlastStyle::Lightning => ReactionBlast::Lightning,
                    BlastStyle::Tnt => ReactionBlast::Tnt,
                },
                intensity: accent.intensity,
            }),
    );
    let arrow_color = Rgb24::new(ELECTRON_ARROW_COLOR).map_err(render_error)?;
    let arrows = resolve_frame_arrows(frame)?
        .into_iter()
        .map(|geometry| {
            Ok(ReactionSceneArrow {
                start: render_point(geometry.start)?,
                control: render_point(geometry.control)?,
                end: render_point(geometry.end)?,
                color: arrow_color.clone(),
            })
        })
        .collect::<Result<_, ReactionError>>()?;
    let molecule_names = frame
        .molecule_names
        .iter()
        .map(|name| {
            let color = name.validate(&frame.canvas)?;
            Ok(ReactionSceneMoleculeName {
                text: name.text.clone(),
                x: name.x,
                y: name.y,
                size: name.size,
                color: Rgb24::new(&color.as_str()[1..]).map_err(render_error)?,
            })
        })
        .collect::<Result<_, ReactionError>>()?;
    let mut scene = ReactionScene {
        width: frame.canvas.width,
        height: frame.canvas.height,
        label_size: frame.label_size,
        background: scene_color(&frame.canvas.background, "canvas background")?,
        atoms,
        bonds,
        highlights,
        arrows,
        molecule_names,
    };
    super::entities::project(frame, &mut scene)?;
    Ok(scene)
}

fn transition_map(
    transitions: &[BondTransition],
) -> Result<BTreeMap<super::types::BondKey<'_>, &BondTransition>, ReactionError> {
    let mut result = BTreeMap::new();
    for transition in transitions {
        let key = transition.bond.key();
        if result.insert(key, transition).is_some() {
            return Err(render_error("frame repeats a transient bond"));
        }
    }
    Ok(result)
}

fn reaction_transition(
    transition: &BondTransition,
) -> Result<ReactionBondTransition, ReactionError> {
    if transition.from_order > 3
        || transition.to_order > 3
        || (transition.from_order == 0 && transition.to_order == 0)
        || transition.from_order == transition.to_order
        || !transition.progress.is_finite()
        || !(0.0..=1.0).contains(&transition.progress)
    {
        return Err(render_error(format!(
            "transient bond {} has invalid order or progress",
            transition.bond.a
        )));
    }
    Ok(ReactionBondTransition {
        from_order: transition.from_order,
        to_order: transition.to_order,
        progress: transition.progress,
    })
}

fn scene_atom(atom: &FrameAtom, ring: bool) -> Result<ReactionSceneAtom, ReactionError> {
    let explicit_hydrogens = u8::try_from(atom.explicit_hydrogens.unwrap_or_default())
        .map_err(|_| render_error(format!("atom {} has too many attached hydrogens", atom.id)))?;
    let formal_charge = i8::try_from(atom.charge)
        .map_err(|_| render_error(format!("atom {} charge is outside renderer range", atom.id)))?;
    let isotope_mass_number = atom.isotope.map(u16::try_from).transpose().map_err(|_| {
        render_error(format!(
            "atom {} isotope is outside renderer range",
            atom.id
        ))
    })?;
    let skeletal = ring
        && atom.element == "C"
        && formal_charge == 0
        && atom.isotope.is_none()
        && atom.marks.is_empty();
    Ok(ReactionSceneAtom {
        entity: None,
        entity_attachment: atom.entity_attachment,
        skeletal,
        id: atom.id.0.clone(),
        element: atom.element.clone(),
        explicit_hydrogens: if skeletal { 0 } else { explicit_hydrogens },
        formal_charge,
        isotope_mass_number,
        position: render_point(atom.position)?,
        marks: atom
            .marks
            .iter()
            .map(render_mark)
            .collect::<Result<_, _>>()?,
        hydrogen_side: atom.hydrogen_side.map(|side| match side {
            HydrogenSide::Left => ReactionHydrogenSide::Left,
            HydrogenSide::Right => ReactionHydrogenSide::Right,
            HydrogenSide::Above => ReactionHydrogenSide::Above,
            HydrogenSide::Below => ReactionHydrogenSide::Below,
        }),
    })
}

fn render_mark(mark: &FrameMark) -> Result<AtomMarkRenderFacts, ReactionError> {
    let kind = if mark.dotted {
        AtomMarkRenderKind::DottedElectronpair
    } else {
        AtomMarkRenderKind::Electronpair
    };
    AtomMarkRenderFacts::new(
        kind,
        render_point(mark.offset)?,
        mark.offset.y.atan2(mark.offset.x).to_degrees(),
        PositiveFinite::new(mark.size).map_err(render_error)?,
        false,
        PositiveFinite::new(mark.stroke_width).map_err(render_error)?,
        RenderPaintV3::document_foreground(),
    )
    .map_err(render_error)
}

fn render_point(point: Point) -> Result<RenderPoint, ReactionError> {
    RenderPoint::new(point.x, point.y).map_err(render_error)
}

fn scene_color(color: &str, label: &str) -> Result<Rgb24, ReactionError> {
    let canonical = admitted_color(color, label)?;
    Rgb24::new(&canonical.as_str()[1..]).map_err(render_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reaction::{AtomId, BondRef};

    #[test]
    fn wedge_survives_adjacent_order_change_until_its_own_stroke_splits() {
        use crate::reaction::{ReactionCanvas, input::frame_from_cdml};

        for (parity, style) in [
            ("clockwise", ReactionBondStyle::SolidWedge),
            ("counterClockwise", ReactionBondStyle::HashedWedge),
        ] {
            let source = format!(
                r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="m">
                <atom id="c" name="C" explicit_hydrogens="1"><point x="200" y="200"/></atom>
                <atom id="f" name="F"><point x="200" y="320"/></atom>
                <atom id="o" name="O"><point x="100" y="140"/></atom>
                <atom id="r" name="C"><point x="300" y="140"/></atom>
                <bond id="cf" start="c" end="f" type="n1"/>
                <bond id="co" start="c" end="o" type="n1"/>
                <bond id="cr" start="c" end="r" type="n1"/>
                <stereoSemantics><tetrahedral center="0" ligands="1,2,3,H" parity="{parity}"/></stereoSemantics>
                </molecule></cdml>"#
            );
            let mut frame = frame_from_cdml(&source, &ReactionCanvas::default()).unwrap();
            let transition = |i: usize, to_order| BondTransition {
                bond: frame.bonds[i].bond.clone(),
                from_order: 1,
                to_order,
                progress: 0.0,
            };
            frame.transitions = vec![transition(0, 0), transition(1, 2)];
            frame.transitions[1].progress = 0.25;
            let intact = scene_from_frame(&frame).unwrap();
            assert_eq!(intact.bonds[0].style, Some(style));
            assert_eq!(intact.bonds[1].transition.unwrap().progress, 0.25);
            frame.transitions[0].progress = 0.1;
            let split = scene_from_frame(&frame).unwrap();
            assert!(split.bonds.iter().all(|bond| bond.style.is_none()));
            assert_eq!(split.bonds[0].transition.unwrap().progress, 0.1);
        }
    }

    #[test]
    fn transition_bridge_rejects_invalid_visual_states() {
        let bond = BondRef {
            a: AtomId("m/a".to_owned()),
            b: AtomId("m/b".to_owned()),
        };
        let valid = BondTransition {
            bond: bond.clone(),
            from_order: 1,
            to_order: 0,
            progress: 0.5,
        };
        assert_eq!(
            reaction_transition(&valid)
                .expect("valid split transition")
                .progress,
            0.5
        );
        for invalid in [
            BondTransition {
                bond: bond.clone(),
                from_order: 0,
                to_order: 0,
                progress: 0.5,
            },
            BondTransition {
                bond: bond.clone(),
                from_order: 1,
                to_order: 1,
                progress: 0.5,
            },
            BondTransition {
                bond,
                from_order: 1,
                to_order: 0,
                progress: f64::NAN,
            },
        ] {
            assert!(reaction_transition(&invalid).is_err());
        }
    }
}
