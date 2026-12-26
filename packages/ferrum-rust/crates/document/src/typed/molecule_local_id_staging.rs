//! Stage molecule-local atom and bond identity for immutable reaction projections.

use std::collections::{BTreeMap, HashMap, HashSet};

use ferrum_core::RecordKind;
use xot::{Node, Xot};

use super::{TypedDocument, TypedDocumentError, map_indexed_identity_error};
use crate::{
    IndexedDocument, IndexedDocumentError, XmlDocument, XmlInputBudgetV1, is_ferrum_cdml_name,
};

const STAGED_ID_PREFIX: &str = "ferrum-reaction-stage-record-";

struct RecordSite {
    molecule: Node,
    record: Node,
    kind: RecordKind,
}

struct StagedIdentity {
    id: String,
    kind: RecordKind,
}

impl TypedDocument {
    /// Admit a reaction-only document with molecule-local atom and bond IDs.
    ///
    /// The returned map restores authored atom IDs to projections. The admitted tree uses
    /// native, globally unique IDs and is intended only as an observation source.
    #[doc(hidden)]
    pub fn stage_molecule_local_ids(
        source: &str,
        budget: XmlInputBudgetV1,
    ) -> Result<(Self, BTreeMap<String, String>), TypedDocumentError> {
        let mut xml = XmlDocument::parse_with_budget(source, budget)?;
        let source_ids = stage_repeated_ids(&mut xml);
        let indexed = IndexedDocument::from_xml(xml)
            .map_err(IndexedDocumentError::from)
            .map_err(|error| map_indexed_identity_error(source, error))?;
        Ok((Self::from_indexed(indexed)?, source_ids))
    }
}

fn stage_repeated_ids(xml: &mut XmlDocument) -> BTreeMap<String, String> {
    let tree = &mut xml.tree;
    let root = tree
        .document_element(xml.document)
        .expect("budgeted XML has a document element");
    if !is_cdml_element(tree, root, "cdml") {
        return BTreeMap::new();
    }
    let id = tree.add_name("id");
    let start = tree.add_name("start");
    let end = tree.add_name("end");
    let template_atom = tree.add_name("atom");
    let template_first_bond = tree.add_name("bond_first");
    let template_second_bond = tree.add_name("bond_second");
    let mut declarations = HashMap::new();
    let mut reserved = HashSet::new();
    for node in tree
        .descendants(root)
        .filter(|&node| tree.element(node).is_some())
    {
        for (name, value) in tree.attributes(node).iter() {
            if name == id {
                *declarations.entry(value.as_str()).or_insert(0_usize) += 1;
            }
            // Reserve literal references as well as declarations. A missing endpoint
            // must never become valid because a synthetic spelling was allocated.
            if value.starts_with(STAGED_ID_PREFIX) {
                reserved.insert(value.as_str());
            }
        }
    }

    let mut sites_by_id = BTreeMap::<&str, Vec<RecordSite>>::new();
    for molecule in tree
        .children(root)
        .filter(|&node| is_cdml_element(tree, node, "molecule"))
    {
        for record in tree.children(molecule) {
            let kind = if is_cdml_element(tree, record, "atom") {
                RecordKind::Atom
            } else if is_cdml_element(tree, record, "bond") {
                RecordKind::Bond
            } else {
                continue;
            };
            if let Some(value) = tree
                .get_attribute(record, id)
                .filter(|value| !value.trim().is_empty())
            {
                sites_by_id.entry(value).or_default().push(RecordSite {
                    molecule,
                    record,
                    kind,
                });
            }
        }
    }

    let mut originals = BTreeMap::new();
    let mut aliases_by_molecule = HashMap::<Node, HashMap<String, StagedIdentity>>::new();
    let mut rewrites = Vec::new();
    let mut aliases = (0..)
        .map(|index| format!("{STAGED_ID_PREFIX}{index}"))
        .filter(|alias| !reserved.contains(alias.as_str()));
    for (original, sites) in sites_by_id {
        if sites.len() < 2 || declarations.get(original) != Some(&sites.len()) {
            continue;
        }
        let molecule_count = sites
            .iter()
            .map(|site| site.molecule)
            .collect::<HashSet<_>>()
            .len();
        if molecule_count != sites.len() {
            continue;
        }
        for site in sites {
            let alias = aliases
                .next()
                .expect("the finite XML source cannot reserve every alias");
            if site.kind == RecordKind::Atom {
                originals.insert(alias.clone(), original.to_owned());
            }
            aliases_by_molecule
                .entry(site.molecule)
                .or_default()
                .insert(
                    original.to_owned(),
                    StagedIdentity {
                        id: alias.clone(),
                        kind: site.kind,
                    },
                );
            rewrites.push((site.record, id, alias));
        }
    }
    for (molecule, local_aliases) in aliases_by_molecule {
        for child in tree.children(molecule) {
            let attributes = if is_cdml_element(tree, child, "bond") {
                &[(start, RecordKind::Atom), (end, RecordKind::Atom)][..]
            } else if is_cdml_element(tree, child, "template") {
                &[
                    (template_atom, RecordKind::Atom),
                    (template_first_bond, RecordKind::Bond),
                    (template_second_bond, RecordKind::Bond),
                ][..]
            } else {
                continue;
            };
            for &(attribute, kind) in attributes {
                if let Some(alias) = tree
                    .get_attribute(child, attribute)
                    .and_then(|value| local_aliases.get(value))
                    .filter(|alias| alias.kind == kind)
                {
                    rewrites.push((child, attribute, alias.id.clone()));
                }
            }
        }
    }
    for (node, name, value) in rewrites {
        tree.set_attribute(node, name, value);
    }
    originals
}

fn is_cdml_element(tree: &Xot, node: Node, expected: &str) -> bool {
    tree.element(node).is_some_and(|element| {
        let (name, namespace) = tree.name_ns_str(element.name());
        is_ferrum_cdml_name(name, namespace, expected)
    })
}
