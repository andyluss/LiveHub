//! Declarative extension manifests.
//!
//! The first plugin mechanism is intentionally declarative: extensions declare
//! capabilities, actions, and view contributions, while the host owns the
//! implementation of known actions. Execution requires a future WASM host.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PluginManifest {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub capabilities: Vec<PluginCapability>,
    #[serde(default)]
    pub actions: Vec<PluginAction>,
    #[serde(default)]
    pub views: Vec<PluginView>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PluginCapability {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PluginAction {
    pub id: String,
    pub label: String,
    pub capability: String,
    pub handler: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PluginView {
    pub id: String,
    pub label: String,
    pub location: String,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PluginLoadError {
    pub plugin: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PluginCatalog {
    pub plugins: Vec<PluginManifest>,
    pub errors: Vec<PluginLoadError>,
}

#[derive(Debug, Clone, Default)]
pub struct PluginRegistry {
    plugins: Vec<PluginManifest>,
    errors: Vec<PluginLoadError>,
}

impl PluginRegistry {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn load_dir(root: &Path) -> Self {
        let mut registry = Self::default();
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) => {
                registry.errors.push(PluginLoadError {
                    plugin: root.display().to_string(),
                    error: format!("cannot read plugins directory: {error}"),
                });
                return registry;
            }
        };

        let mut paths = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        paths.sort();

        for path in paths {
            let manifest_path = path.join("plugin.json");
            if !manifest_path.is_file() {
                continue;
            }
            let plugin_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("unknown")
                .to_owned();
            let manifest = fs::read_to_string(&manifest_path)
                .map_err(|error| error.to_string())
                .and_then(|text| {
                    serde_json::from_str::<PluginManifest>(&text).map_err(|error| error.to_string())
                });
            match manifest.and_then(validate) {
                Ok(manifest) => {
                    if registry
                        .plugins
                        .iter()
                        .any(|existing| existing.id == manifest.id)
                    {
                        registry.errors.push(PluginLoadError {
                            plugin: plugin_name,
                            error: format!("duplicate plugin id: {}", manifest.id),
                        });
                    } else {
                        registry.plugins.push(manifest);
                    }
                }
                Err(error) => registry.errors.push(PluginLoadError {
                    plugin: plugin_name,
                    error,
                }),
            }
        }
        registry.plugins.sort_by(|a, b| a.id.cmp(&b.id));
        registry
    }

    pub fn plugins(&self) -> &[PluginManifest] {
        &self.plugins
    }

    pub fn errors(&self) -> &[PluginLoadError] {
        &self.errors
    }

    pub fn catalog(&self) -> PluginCatalog {
        PluginCatalog {
            plugins: self.plugins.clone(),
            errors: self.errors.clone(),
        }
    }

    pub fn find_action(
        &self,
        plugin_id: &str,
        action_id: &str,
    ) -> Option<(&PluginManifest, &PluginAction)> {
        let plugin = self.plugins.iter().find(|plugin| plugin.id == plugin_id)?;
        let action = plugin
            .actions
            .iter()
            .find(|action| action.id == action_id)?;
        Some((plugin, action))
    }
}

fn validate(manifest: PluginManifest) -> Result<PluginManifest, String> {
    if manifest.schema_version != 1 {
        return Err(format!(
            "unsupported schema_version {}; expected 1",
            manifest.schema_version
        ));
    }
    if !valid_id(&manifest.id) {
        return Err("id must use lowercase ASCII letters, digits, and hyphens".to_owned());
    }
    if manifest.name.trim().is_empty() {
        return Err("name must not be empty".to_owned());
    }
    if manifest.version.trim().is_empty() {
        return Err("version must not be empty".to_owned());
    }

    let mut capability_ids = std::collections::HashSet::new();
    for capability in &manifest.capabilities {
        if !valid_capability_id(&capability.id) {
            return Err(format!("invalid capability id: {}", capability.id));
        }
        if capability.label.trim().is_empty() {
            return Err(format!("capability label is empty: {}", capability.id));
        }
        if !capability_ids.insert(capability.id.as_str()) {
            return Err(format!("duplicate capability id: {}", capability.id));
        }
    }

    let mut action_ids = std::collections::HashSet::new();
    for action in &manifest.actions {
        if !valid_id(&action.id) {
            return Err(format!("invalid action id: {}", action.id));
        }
        if action.label.trim().is_empty() {
            return Err(format!("action label is empty: {}", action.id));
        }
        if action.handler.trim().is_empty() {
            return Err(format!("action handler is empty: {}", action.id));
        }
        if !capability_ids.contains(action.capability.as_str()) {
            return Err(format!(
                "action {} references undeclared capability {}",
                action.id, action.capability
            ));
        }
        if !action_ids.insert(action.id.as_str()) {
            return Err(format!("duplicate action id: {}", action.id));
        }
    }

    let mut view_ids = std::collections::HashSet::new();
    for view in &manifest.views {
        if !valid_id(&view.id) {
            return Err(format!("invalid view id: {}", view.id));
        }
        if view.label.trim().is_empty() {
            return Err(format!("view label is empty: {}", view.id));
        }
        if !matches!(view.location.as_str(), "right-rail" | "main") {
            return Err(format!(
                "view {} has unsupported location {}",
                view.id, view.location
            ));
        }
        if let Some(action) = &view.action {
            if !action_ids.contains(action.as_str()) {
                return Err(format!(
                    "view {} references undeclared action {}",
                    view.id, action
                ));
            }
        }
        if !view_ids.insert(view.id.as_str()) {
            return Err(format!("duplicate view id: {}", view.id));
        }
    }
    Ok(manifest)
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn valid_capability_id(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || byte == b'-'
                || byte == b'.'
                || byte == b':'
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(version: u32) -> PluginManifest {
        PluginManifest {
            schema_version: version,
            id: "demo-plugin".to_owned(),
            name: "Demo".to_owned(),
            version: "0.1.0".to_owned(),
            description: "test".to_owned(),
            capabilities: vec![PluginCapability {
                id: "fs.read".to_owned(),
                label: "Read files".to_owned(),
                description: String::new(),
            }],
            actions: vec![PluginAction {
                id: "scan".to_owned(),
                label: "Scan".to_owned(),
                capability: "fs.read".to_owned(),
                handler: "builtin:demo.scan".to_owned(),
            }],
            views: vec![PluginView {
                id: "demo".to_owned(),
                label: "Demo".to_owned(),
                location: "right-rail".to_owned(),
                action: Some("scan".to_owned()),
                description: String::new(),
            }],
        }
    }

    #[test]
    fn validates_declarations() {
        assert!(validate(manifest(1)).is_ok());
        assert!(validate(manifest(2)).is_err());
        let mut invalid = manifest(1);
        invalid.actions[0].capability = "missing".to_owned();
        assert!(validate(invalid).is_err());
    }

    #[test]
    fn loads_manifests_and_reports_errors() {
        let root = tempfile::tempdir().expect("tempdir");
        let good = root.path().join("good");
        fs::create_dir_all(&good).expect("create dir");
        fs::write(
            good.join("plugin.json"),
            serde_json::to_string(&manifest(1)).expect("manifest"),
        )
        .expect("write manifest");
        let bad = root.path().join("bad");
        fs::create_dir_all(&bad).expect("create dir");
        fs::write(bad.join("plugin.json"), "{").expect("write bad manifest");

        let registry = PluginRegistry::load_dir(root.path());
        assert_eq!(registry.plugins().len(), 1);
        assert_eq!(registry.plugins()[0].id, "demo-plugin");
        assert_eq!(registry.errors().len(), 1);
        assert!(registry.find_action("demo-plugin", "scan").is_some());
        assert!(registry.find_action("demo-plugin", "missing").is_none());
    }
}
