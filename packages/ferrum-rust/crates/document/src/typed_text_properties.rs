//! Structured direct-root Text mutation preserving unrelated retained XML.

use xot::{Node, Xot};

use super::{
    AuthoredTextRun, CDML_NAMESPACE, PersistentId, TextPropertiesPatch, TextPropertyChange,
    TypedClass, TypedDocument, TypedDocumentError, authored_text_v1::encode_runs, element_name,
};

impl TypedDocument {
    /// Return a detached candidate with one complete Text-properties patch applied.
    pub(crate) fn with_text_properties(
        &self,
        patch: &TextPropertiesPatch,
    ) -> Result<Option<Self>, TypedDocumentError> {
        let Some(record) = self.resolve_document_object_id(patch.text_object_id())? else {
            return Ok(None);
        };
        if record.class() != TypedClass::CanvasText || record.path().components().len() != 1 {
            return Ok(None);
        }
        let text_id = source_id(record)?;

        let mut candidate = self.detached_candidate()?;
        let indexed = candidate.detached_indexed_mut();
        let text = direct_text(
            &mut indexed.xml.tree,
            indexed.xml.document,
            text_id.as_str(),
        );
        let Some(text) = text else {
            return Ok(None);
        };
        let (point, ftext) = editable_core(&indexed.xml.tree, text, &text_id)?;
        let create_font = patch.changes().iter().any(|change| {
            matches!(
                change,
                TextPropertyChange::FontFace(_)
                    | TextPropertyChange::FontSize(_)
                    | TextPropertyChange::Color(_)
            )
        });
        let font = editable_font(&mut indexed.xml.tree, text, point, &text_id, create_font)?;
        apply_changes(
            &mut indexed.xml.tree,
            text,
            ftext,
            font,
            patch.changes(),
            &text_id,
        )?;
        let serialized = candidate.to_xml()?;
        Self::parse(&serialized).map(Some)
    }
}

fn source_id(record: &super::TypedRecord) -> Result<PersistentId, TypedDocumentError> {
    let fallback = PersistentId::new("text").expect("closed fallback ID is valid");
    record
        .attribute("id")
        .and_then(|source_id| PersistentId::new(source_id.to_owned()).ok())
        .ok_or(TypedDocumentError::InvalidTextStructure(fallback))
}

fn direct_text(tree: &mut Xot, document: Node, identifier: &str) -> Option<Node> {
    let id_name = tree.add_name("id");
    let root = tree
        .document_element(document)
        .expect("a parsed CDML document has a document element");
    tree.children(root).find(|node| {
        is_cdml_element(tree, *node, "text")
            && tree.get_attribute(*node, id_name) == Some(identifier)
    })
}

fn editable_core(
    tree: &Xot,
    text: Node,
    text_id: &PersistentId,
) -> Result<(Node, Node), TypedDocumentError> {
    let points = tree
        .children(text)
        .filter(|node| is_cdml_element(tree, *node, "point"))
        .collect::<Vec<_>>();
    let ftexts = tree
        .children(text)
        .filter(|node| is_cdml_element(tree, *node, "ftext"))
        .collect::<Vec<_>>();
    match (points.as_slice(), ftexts.as_slice()) {
        ([point], [ftext]) => Ok((*point, *ftext)),
        _ => Err(TypedDocumentError::InvalidTextStructure(text_id.clone())),
    }
}

fn editable_font(
    tree: &mut Xot,
    text: Node,
    point: Node,
    text_id: &PersistentId,
    create: bool,
) -> Result<Option<Node>, TypedDocumentError> {
    let fonts = tree
        .children(text)
        .filter(|node| is_cdml_element(tree, *node, "font"))
        .collect::<Vec<_>>();
    match fonts.as_slice() {
        [font] => Ok(Some(*font)),
        [] if !create => Ok(None),
        [] => {
            let namespace = element_name(tree, text)
                .expect("a typed Text is an element")
                .1;
            let name = element_name_id(tree, "font", &namespace);
            let font = tree.new_element(name);
            tree.insert_after(point, font)
                .map_err(TypedDocumentError::Mutation)?;
            Ok(Some(font))
        }
        _ => Err(TypedDocumentError::AmbiguousTextFonts(text_id.clone())),
    }
}

fn apply_changes(
    tree: &mut Xot,
    text: Node,
    ftext: Node,
    font: Option<Node>,
    changes: &[TextPropertyChange],
    text_id: &PersistentId,
) -> Result<(), TypedDocumentError> {
    for change in changes {
        match change {
            TextPropertyChange::Runs(runs) => replace_runs(tree, ftext, runs, text_id)?,
            TextPropertyChange::FontFace(value) => set(
                tree,
                font.expect("family edits resolve one direct font"),
                "family",
                value.cdml_family(),
            ),
            TextPropertyChange::FontSize(value) => set(
                tree,
                font.expect("size edits resolve one direct font"),
                "size",
                value.to_string(),
            ),
            TextPropertyChange::Color(value) => set(
                tree,
                font.expect("color edits resolve one direct font"),
                "color",
                value.as_str(),
            ),
            TextPropertyChange::BackgroundColor(Some(value)) => {
                set(tree, text, "background-color", value.as_str())
            }
            TextPropertyChange::BackgroundColor(None) => set(tree, text, "background-color", ""),
        }
    }
    Ok(())
}

fn replace_runs(
    tree: &mut Xot,
    ftext: Node,
    runs: &[AuthoredTextRun],
    text_id: &PersistentId,
) -> Result<(), TypedDocumentError> {
    let children = tree.children(ftext).collect::<Vec<_>>();
    if children.iter().any(|node| tree.text(*node).is_none()) {
        return Err(TypedDocumentError::InvalidTextStructure(text_id.clone()));
    }
    for child in children {
        tree.remove(child).map_err(TypedDocumentError::Mutation)?;
    }
    tree.append_text(ftext, &encode_runs(runs))
        .map_err(TypedDocumentError::Mutation)
}

fn set(tree: &mut Xot, node: Node, name: &str, value: impl AsRef<str>) {
    let name = tree.add_name(name);
    tree.set_attribute(node, name, value.as_ref());
}

fn element_name_id(tree: &mut Xot, local_name: &str, namespace: &str) -> xot::NameId {
    if namespace.is_empty() {
        tree.add_name(local_name)
    } else {
        let namespace = tree.add_namespace(namespace);
        tree.add_name_ns(local_name, namespace)
    }
}

fn is_cdml_element(tree: &Xot, node: Node, expected: &str) -> bool {
    element_name(tree, node).is_some_and(|(local_name, namespace)| {
        local_name == expected && (namespace == CDML_NAMESPACE)
    })
}
