//! Use the same ownership boundary for analysis, navigation and cache invalidation.
use super::{read_lock, write_lock, Backend, LinguiniDocument, Uri, WorkspaceIndex};
use crate::host::uri_to_file_path;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(PartialEq, Eq)]
enum Scope {
    // The index is held under a read lock for the lifetime of each lookup.
    Project(usize),
    Directory(PathBuf),
    Single(String),
}

fn scope(index: &WorkspaceIndex, uri: &Uri) -> Scope {
    let Some(path) = uri_to_file_path(uri) else {
        return Scope::Single(uri.to_string());
    };
    let owner = index
        .projects
        .iter()
        .enumerate()
        .filter(|(_, project)| {
            let context = &project.context;
            path.starts_with(&context.schema_root) || path.starts_with(&context.locale_root)
        })
        .max_by_key(|(_, project)| project.context.root.components().count());
    match owner {
        Some((id, _)) => Scope::Project(id),
        None => Scope::Directory(path.parent().unwrap_or(&path).to_owned()),
    }
}

fn file_path(document: &LinguiniDocument) -> Option<PathBuf> {
    uri_to_file_path(&document.uri.parse().ok()?)
}

impl Backend {
    // Called with the open-document write lock, before scheduling notifications.
    pub(super) fn invalidate_related(&self, document: &LinguiniDocument) {
        let Ok(uri) = document.uri.parse() else {
            return;
        };
        let index = read_lock(&self.workspace_index);
        let owner = scope(&index, &uri);
        write_lock(&self.diagnostic_cache).retain(|candidate, _| scope(&index, candidate) != owner);
    }

    pub(super) fn workspace_documents_for(
        &self,
        document: &LinguiniDocument,
    ) -> Vec<LinguiniDocument> {
        self.scoped_documents(document, true)
    }

    pub(super) fn related_open_documents(
        &self,
        document: &LinguiniDocument,
    ) -> Vec<LinguiniDocument> {
        self.scoped_documents(document, false)
    }

    fn scoped_documents(
        &self,
        document: &LinguiniDocument,
        include_saved: bool,
    ) -> Vec<LinguiniDocument> {
        let Ok(uri) = document.uri.parse() else {
            return vec![document.clone()];
        };
        let open = read_lock(&self.documents);
        let index = read_lock(&self.workspace_index);
        let owner = scope(&index, &uri);
        let mut documents = Vec::new();
        let mut saved = HashMap::new();
        if let (true, Scope::Project(id)) = (include_saved, &owner) {
            for source in &index.projects[*id].documents {
                if let Some(path) = file_path(source) {
                    saved.insert(path, documents.len());
                }
                documents.push(source.clone());
            }
        }
        for (candidate, buffer) in open.iter() {
            if scope(&index, candidate) != owner {
                continue;
            }
            if let Some(position) = uri_to_file_path(candidate).and_then(|path| saved.get(&path)) {
                documents[*position] = buffer.clone();
            } else {
                documents.push(buffer.clone());
            }
        }
        documents
    }

    pub(super) fn enrich_document(&self, document: &mut LinguiniDocument) {
        let Ok(uri) = document.uri.parse() else {
            return;
        };
        let index = read_lock(&self.workspace_index);
        if let Scope::Project(id) = scope(&index, &uri) {
            let path = uri_to_file_path(&uri);
            if let Some(indexed) = index.projects[id]
                .documents
                .iter()
                .find(|candidate| file_path(candidate) == path)
            {
                document.copy_source_context(indexed);
                return;
            }
        }
        document.clear_source_context();
    }
}
