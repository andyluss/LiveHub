//! Read-only Chrome profile bookmark discovery and reporting.
#![forbid(unsafe_code)]

use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const CHROME_EPOCH_UNIX_SECONDS: i64 = 11_644_473_600;
const MAX_DUPLICATE_GROUPS: usize = 50;

#[derive(Debug, Error)]
pub enum ScanError {
    #[error("Chrome bookmarks root was not found: {0}")]
    RootNotFound(PathBuf),
    #[error("no Chrome profiles with a Bookmarks file were found under {0}")]
    NoProfiles(PathBuf),
    #[error("failed to read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error(
        "无权限读取 Chrome 书签目录 {0}。macOS：请在“系统设置 → 隐私与安全性 → 完全磁盘访问权限”中给运行 livehubd 的终端或应用授权，重启 daemon 后重试；也可以把可读副本路径传给 LIVEHUB_CHROME_ROOT。"
    )]
    PermissionDenied(PathBuf),
    #[error("Bookmarks file is not valid JSON ({path}): {source}")]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
}

impl ScanError {
    pub fn remediation(&self) -> Option<&'static str> {
        match self {
            Self::PermissionDenied(_) => Some(
                "macOS: 系统设置 → 隐私与安全性 → 完全磁盘访问权限，给运行 livehubd 的终端或应用授权；重启 daemon 后重试。也可以把 Chrome profile 复制到可读目录，并用 LIVEHUB_CHROME_ROOT 指定。",
            ),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanReport {
    pub root: String,
    pub scanned_at: String,
    pub profiles: Vec<ProfileReport>,
    pub profile_inventory: Vec<ProfileInventory>,
    pub total_bookmarks: usize,
    pub total_folders: usize,
    pub unique_urls: usize,
    pub duplicate_url_groups: usize,
    pub duplicate_occurrences: usize,
    pub duplicate_groups: Vec<DuplicateGroup>,
    pub protocols: BTreeMap<String, usize>,
    pub flagged_protocols: Vec<String>,
    pub date_added_min: Option<String>,
    pub date_added_max: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileReport {
    pub profile: String,
    pub display_name: Option<String>,
    pub source: String,
    pub bookmarks: usize,
    pub folders: usize,
    pub roots: BTreeMap<String, usize>,
    pub folder_list: Vec<FolderReport>,
    pub protocols: BTreeMap<String, usize>,
    pub duplicate_url_groups: usize,
    pub flagged_protocols: Vec<String>,
    pub date_added_min: Option<String>,
    pub date_added_max: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileInventory {
    pub profile: String,
    pub display_name: Option<String>,
    pub status: String,
    pub bookmarks_file: bool,
    pub bookmarks: usize,
    pub included: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FolderReport {
    pub root: String,
    pub path: Vec<String>,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DuplicateGroup {
    pub url: String,
    pub count: usize,
    pub profiles: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScannedBookmark {
    pub profile: String,
    pub profile_name: Option<String>,
    pub guid: Option<String>,
    pub external_id: String,
    pub root: String,
    pub folder_path: Vec<String>,
    pub title: String,
    pub url: String,
    pub domain: String,
    pub date_added: Option<String>,
    pub date_last_used: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ScanOutput {
    pub report: ScanReport,
    pub entries: Vec<ScannedBookmark>,
}

#[derive(Default)]
struct WalkResult {
    bookmarks: Vec<ScannedBookmark>,
    folders: Vec<FolderReport>,
    roots: BTreeMap<String, usize>,
    warnings: Vec<String>,
}

pub fn default_chrome_root() -> Option<PathBuf> {
    if let Ok(value) = std::env::var("LIVEHUB_CHROME_ROOT") {
        if !value.trim().is_empty() {
            return Some(PathBuf::from(value));
        }
    }
    #[cfg(target_os = "macos")]
    let root = {
        let home = std::env::var_os("HOME")?;
        Some(
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Google")
                .join("Chrome"),
        )
    };
    #[cfg(target_os = "linux")]
    let root = {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join(".config").join("google-chrome"))
    };
    #[cfg(target_os = "windows")]
    let root = {
        let local = std::env::var_os("LOCALAPPDATA")?;
        Some(
            PathBuf::from(local)
                .join("Google")
                .join("Chrome")
                .join("User Data"),
        )
    };
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    let root = None;
    root
}

pub fn scan_default() -> Result<ScanReport, ScanError> {
    let root = default_chrome_root().ok_or_else(|| {
        ScanError::RootNotFound(PathBuf::from(
            "could not determine a Chrome user data directory",
        ))
    })?;
    scan_root(&root)
}

pub fn scan_root(root: &Path) -> Result<ScanReport, ScanError> {
    scan_root_full(root).map(|output| output.report)
}

pub fn scan_default_full() -> Result<ScanOutput, ScanError> {
    let root = default_chrome_root().ok_or_else(|| {
        ScanError::RootNotFound(PathBuf::from(
            "could not determine a Chrome user data directory",
        ))
    })?;
    scan_root_full(&root)
}

pub fn scan_root_full(root: &Path) -> Result<ScanOutput, ScanError> {
    if !root.is_dir() {
        return Err(ScanError::RootNotFound(root.to_path_buf()));
    }
    let local_state = read_local_state(root);
    let info_cache = local_state
        .get("profile")
        .and_then(|value| value.get("info_cache"))
        .and_then(Value::as_object);
    let mut profile_names = info_cache
        .into_iter()
        .flat_map(|object| object.keys().cloned())
        .collect::<BTreeSet<_>>();
    let mut directory_names = fs::read_dir(root)
        .map_err(|source| read_error(root.to_path_buf(), source))?
        .filter_map(Result::ok)
        .filter(|entry| {
            let path = entry.path();
            path.is_dir()
                && (path.join("Bookmarks").is_file()
                    || path.join("AccountBookmarks").is_file()
                    || entry
                        .file_name()
                        .to_str()
                        .is_some_and(is_candidate_profile_dir))
        })
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .collect::<Vec<_>>();
    directory_names.sort();
    profile_names.extend(directory_names);

    let mut profiles = Vec::new();
    let mut profile_inventory = Vec::new();
    let mut all_entries = Vec::new();
    let mut warnings = Vec::new();
    for profile in profile_names {
        let profile_path = root.join(&profile);
        let bookmarks_path = profile_path.join("Bookmarks");
        let account_path = profile_path.join("AccountBookmarks");
        let display_name = info_cache
            .and_then(|object| object.get(&profile))
            .and_then(|value| value.get("name"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let mut source_paths = Vec::new();
        if bookmarks_path.is_file() {
            source_paths.push(bookmarks_path.clone());
        }
        if account_path.is_file() {
            source_paths.push(account_path.clone());
        }
        let bookmarks_file = !source_paths.is_empty();
        if bookmarks_file {
            match read_profile(&profile, display_name.as_deref(), &source_paths) {
                Ok(result) => {
                    let profile_warnings = result.warnings.clone();
                    let mut report =
                        summarize_profile(&profile, display_name.clone(), result, &mut all_entries);
                    report.warnings.shrink_to_fit();
                    profile_inventory.push(ProfileInventory {
                        profile: profile.clone(),
                        display_name,
                        status: "scanned".to_owned(),
                        bookmarks_file: true,
                        bookmarks: report.bookmarks,
                        included: true,
                        warnings: profile_warnings,
                    });
                    profiles.push(report);
                }
                Err(error) => {
                    let message = error.to_string();
                    warnings.push(format!("{profile}: {message}"));
                    profile_inventory.push(ProfileInventory {
                        profile,
                        display_name,
                        status: "unreadable".to_owned(),
                        bookmarks_file: true,
                        bookmarks: 0,
                        included: false,
                        warnings: vec![message],
                    });
                }
            }
        } else if profile_path.is_dir() {
            profile_inventory.push(ProfileInventory {
                profile,
                display_name,
                status: "no_bookmarks_file".to_owned(),
                bookmarks_file: false,
                bookmarks: 0,
                included: false,
                warnings: vec![
                    "Bookmarks file not found (empty/new/guest profile or unsaved state)"
                        .to_owned(),
                ],
            });
        } else {
            let message = "directory not found under Chrome user data root".to_owned();
            warnings.push(format!("{profile}: {message}"));
            profile_inventory.push(ProfileInventory {
                profile,
                display_name,
                status: "missing_directory".to_owned(),
                bookmarks_file: false,
                bookmarks: 0,
                included: false,
                warnings: vec![message],
            });
        }
    }

    if profiles.is_empty() {
        return Err(ScanError::NoProfiles(root.to_path_buf()));
    }

    let duplicate_groups = duplicate_groups(&all_entries);
    let duplicate_url_groups = duplicate_groups.len();
    let duplicate_occurrences = duplicate_groups.iter().map(|group| group.count).sum();
    let mut protocols = BTreeMap::new();
    let mut date_min: Option<String> = None;
    let mut date_max: Option<String> = None;
    for entry in &all_entries {
        *protocols.entry(protocol_of(&entry.url)).or_insert(0) += 1;
        if let Some(date) = &entry.date_added {
            date_min = Some(match date_min.take() {
                Some(current) if current <= *date => current,
                _ => date.clone(),
            });
            date_max = Some(match date_max.take() {
                Some(current) if current >= *date => current,
                _ => date.clone(),
            });
        }
    }
    let flagged_protocols = protocols
        .keys()
        .filter(|protocol| !matches!(protocol.as_str(), "http" | "https"))
        .cloned()
        .collect::<Vec<_>>();
    let total_folders = profiles.iter().map(|profile| profile.folders).sum();
    let total_bookmarks = all_entries.len();
    let duplicate_groups = duplicate_groups
        .into_iter()
        .take(MAX_DUPLICATE_GROUPS)
        .collect();

    let report = ScanReport {
        root: root.display().to_string(),
        scanned_at: now_rfc3339(),
        profiles,
        profile_inventory,
        total_bookmarks,
        total_folders,
        unique_urls: unique_url_count(&all_entries),
        duplicate_url_groups,
        duplicate_occurrences,
        duplicate_groups,
        protocols,
        flagged_protocols,
        date_added_min: date_min,
        date_added_max: date_max,
        warnings,
    };
    Ok(ScanOutput {
        report,
        entries: all_entries,
    })
}

fn is_candidate_profile_dir(name: &str) -> bool {
    name == "Default"
        || name == "Guest Profile"
        || name == "System Profile"
        || name.starts_with("Profile ")
}

fn read_error(path: PathBuf, source: std::io::Error) -> ScanError {
    if source.kind() == std::io::ErrorKind::PermissionDenied {
        ScanError::PermissionDenied(path)
    } else {
        ScanError::Read { path, source }
    }
}

fn read_profile(
    profile: &str,
    profile_name: Option<&str>,
    paths: &[PathBuf],
) -> Result<WalkResult, ScanError> {
    let mut documents = Vec::new();
    let mut first_error: Option<ScanError> = None;
    let mut warnings = Vec::new();
    for path in paths {
        match read_json_document(path) {
            Ok(document) => documents.push(document),
            Err(error) => {
                warnings.push(error.to_string());
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
    }
    let mut documents = documents.into_iter();
    let Some(mut document) = documents.next() else {
        return Err(first_error.unwrap_or_else(|| ScanError::Read {
            path: paths.first().cloned().unwrap_or_default(),
            source: std::io::Error::new(std::io::ErrorKind::InvalidData, "no bookmark documents"),
        }));
    };
    for incoming in documents {
        merge_roots(&mut document, &incoming, &mut warnings);
    }
    let mut result = WalkResult {
        warnings,
        ..WalkResult::default()
    };
    let roots = document.get("roots").and_then(Value::as_object);
    let Some(roots) = roots else {
        result
            .warnings
            .push("Bookmarks file has no roots object".to_owned());
        return Ok(result);
    };
    for (root_key, node) in roots {
        let before = result.bookmarks.len();
        walk_node(
            node,
            root_key,
            &mut Vec::new(),
            profile,
            profile_name,
            &mut result,
        );
        result
            .roots
            .insert(root_key.clone(), result.bookmarks.len() - before);
    }
    Ok(result)
}

fn read_json_document(path: &Path) -> Result<Value, ScanError> {
    let text = fs::read_to_string(path).map_err(|source| read_error(path.to_path_buf(), source))?;
    serde_json::from_str(&text).map_err(|source| ScanError::Json {
        path: path.to_path_buf(),
        source,
    })
}

fn merge_roots(base: &mut Value, incoming: &Value, warnings: &mut Vec<String>) {
    let Some(base_roots) = base.get_mut("roots").and_then(Value::as_object_mut) else {
        warnings.push("base bookmark file had no roots; using the other file".to_owned());
        *base = incoming.clone();
        return;
    };
    let Some(incoming_roots) = incoming.get("roots").and_then(Value::as_object) else {
        warnings.push("cannot merge bookmark file without roots".to_owned());
        return;
    };
    for (root_key, incoming_node) in incoming_roots {
        if let Some(existing) = base_roots.get_mut(root_key) {
            merge_folder(existing, incoming_node, warnings);
        } else {
            base_roots.insert(root_key.clone(), incoming_node.clone());
        }
    }
}

fn merge_folder(base: &mut Value, incoming: &Value, warnings: &mut Vec<String>) {
    if base.get("type").and_then(Value::as_str) != Some("folder")
        || incoming.get("type").and_then(Value::as_str) != Some("folder")
    {
        warnings.push("skipped merging a non-folder root".to_owned());
        return;
    }
    let incoming_children = incoming
        .get("children")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if !base.get("children").is_some_and(Value::is_array) {
        if let Some(object) = base.as_object_mut() {
            object.insert("children".to_owned(), Value::Array(Vec::new()));
        }
    }
    let Some(base_children) = base.get_mut("children").and_then(Value::as_array_mut) else {
        warnings.push("skipped merging a folder without children".to_owned());
        return;
    };
    for child in incoming_children {
        if child.get("type").and_then(Value::as_str) == Some("folder") {
            let name = child.get("name").and_then(Value::as_str);
            if let Some(existing) = base_children.iter_mut().find(|candidate| {
                candidate.get("type").and_then(Value::as_str) == Some("folder")
                    && candidate.get("name").and_then(Value::as_str) == name
            }) {
                merge_folder(existing, &child, warnings);
                continue;
            }
        }
        base_children.push(child);
    }
}

fn walk_node(
    node: &Value,
    root_key: &str,
    path: &mut Vec<String>,
    profile: &str,
    profile_name: Option<&str>,
    result: &mut WalkResult,
) {
    match node.get("type").and_then(Value::as_str) {
        Some("url") => {
            let Some(url) = node.get("url").and_then(Value::as_str) else {
                result.warnings.push(format!(
                    "url node without url in {}: {}",
                    root_key,
                    node.get("name").and_then(Value::as_str).unwrap_or("?")
                ));
                return;
            };
            let title = node
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let guid = node
                .get("guid")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
                .map(str::to_owned);
            let date_added = parse_chrome_time(node.get("date_added"));
            let external_id = guid.clone().unwrap_or_else(|| {
                fallback_external_id(profile, root_key, path, &title, url, date_added.as_deref())
            });
            result.bookmarks.push(ScannedBookmark {
                profile: profile.to_owned(),
                profile_name: profile_name.map(str::to_owned),
                guid,
                external_id,
                root: root_key.to_owned(),
                folder_path: path.clone(),
                title,
                url: url.to_owned(),
                domain: domain_of(url),
                date_added,
                date_last_used: parse_chrome_time(node.get("date_last_used")),
            });
        }
        Some("folder") => {
            let name = node
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .unwrap_or("未命名文件夹")
                .to_owned();
            path.push(name);
            let before = result.bookmarks.len();
            if let Some(children) = node.get("children").and_then(Value::as_array) {
                for child in children {
                    walk_node(child, root_key, path, profile, profile_name, result);
                }
            }
            let count = result.bookmarks.len() - before;
            result.folders.push(FolderReport {
                root: root_key.to_owned(),
                path: path.clone(),
                count,
            });
            path.pop();
        }
        Some(other) => result
            .warnings
            .push(format!("unknown bookmark node type in {root_key}: {other}")),
        None => result
            .warnings
            .push(format!("bookmark node without type in {root_key}")),
    }
}

fn summarize_profile(
    profile: &str,
    display_name: Option<String>,
    result: WalkResult,
    all_entries: &mut Vec<ScannedBookmark>,
) -> ProfileReport {
    let mut protocols = BTreeMap::new();
    let mut date_min: Option<String> = None;
    let mut date_max: Option<String> = None;
    for entry in &result.bookmarks {
        *protocols.entry(protocol_of(&entry.url)).or_insert(0) += 1;
        if let Some(date) = &entry.date_added {
            date_min = Some(match date_min.take() {
                Some(current) if current <= *date => current,
                _ => date.clone(),
            });
            date_max = Some(match date_max.take() {
                Some(current) if current >= *date => current,
                _ => date.clone(),
            });
        }
    }
    let flagged_protocols = protocols
        .keys()
        .filter(|protocol| !matches!(protocol.as_str(), "http" | "https"))
        .cloned()
        .collect::<Vec<_>>();
    let duplicate_url_groups = duplicate_groups(&result.bookmarks).len();
    let bookmarks = result.bookmarks.len();
    all_entries.extend(result.bookmarks);
    ProfileReport {
        profile: profile.to_owned(),
        display_name,
        source: "chrome-json".to_owned(),
        bookmarks,
        folders: result.folders.len(),
        roots: result.roots,
        folder_list: result.folders,
        protocols,
        duplicate_url_groups,
        flagged_protocols,
        date_added_min: date_min,
        date_added_max: date_max,
        warnings: result.warnings,
    }
}

fn read_local_state(root: &Path) -> Value {
    fs::read_to_string(root.join("Local State"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null)
}

fn duplicate_groups(entries: &[ScannedBookmark]) -> Vec<DuplicateGroup> {
    let mut by_url: HashMap<&str, Vec<&ScannedBookmark>> = HashMap::new();
    for entry in entries {
        by_url.entry(entry.url.as_str()).or_default().push(entry);
    }
    let mut groups = by_url
        .into_iter()
        .filter(|(_, entries)| entries.len() > 1)
        .map(|(url, entries)| {
            let mut profiles = entries
                .iter()
                .map(|entry| entry.profile.as_str())
                .collect::<Vec<_>>();
            profiles.sort_unstable();
            profiles.dedup();
            DuplicateGroup {
                url: redact_url(url),
                count: entries.len(),
                profiles: profiles.into_iter().map(str::to_owned).collect(),
            }
        })
        .collect::<Vec<_>>();
    groups.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.url.cmp(&b.url)));
    groups
}

fn unique_url_count(entries: &[ScannedBookmark]) -> usize {
    entries
        .iter()
        .map(|entry| entry.url.as_str())
        .collect::<std::collections::HashSet<_>>()
        .len()
}

fn protocol_of(url: &str) -> String {
    let lower = url.trim().to_ascii_lowercase();
    lower
        .split_once(':')
        .map(|(protocol, _)| protocol.trim())
        .filter(|protocol| !protocol.is_empty())
        .unwrap_or("unknown")
        .to_owned()
}

fn domain_of(url: &str) -> String {
    let lower = url.trim().to_ascii_lowercase();
    let Some((_, rest)) = lower.split_once("://") else {
        return String::new();
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    host.split('@').next_back().unwrap_or(host).to_owned()
}

fn fallback_external_id(
    profile: &str,
    root: &str,
    folder_path: &[String],
    title: &str,
    url: &str,
    date_added: Option<&str>,
) -> String {
    let mut hasher = blake3::Hasher::new();
    for part in [
        profile,
        root,
        &folder_path.join("/"),
        title,
        url,
        date_added.unwrap_or(""),
    ] {
        hasher.update(part.as_bytes());
        hasher.update(&[0]);
    }
    hasher.finalize().to_hex().to_string()
}

fn redact_url(url: &str) -> String {
    match url.split_once('?') {
        Some((base, _)) => format!("{base}?<redacted>"),
        None => match url.split_once('#') {
            Some((base, _)) => format!("{base}#<redacted>"),
            None => url.to_owned(),
        },
    }
}

fn parse_chrome_time(value: Option<&Value>) -> Option<String> {
    let value = value?;
    let micros = value
        .as_i64()
        .or_else(|| value.as_str().and_then(|text| text.parse::<i64>().ok()))?;
    if micros <= 0 {
        return None;
    }
    let unix_seconds = micros / 1_000_000 - CHROME_EPOCH_UNIX_SECONDS;
    OffsetDateTime::from_unix_timestamp(unix_seconds)
        .ok()
        .and_then(|date| date.format(&Rfc3339).ok())
}

fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_json() -> Value {
        serde_json::json!({
            "roots": {
                "bookmark_bar": {
                    "type": "folder",
                    "name": "Bookmarks bar",
                    "children": [
                        {
                            "type": "folder",
                            "name": "Design",
                            "children": [
                                {"type": "url", "name": "A", "url": "https://example.com/a", "date_added": "13350000000000000"},
                                {"type": "url", "name": "A duplicate", "url": "https://example.com/a"}
                            ]
                        },
                        {"type": "url", "name": "Script", "url": "javascript:alert(1)"}
                    ]
                },
                "other": {
                    "type": "folder",
                    "name": "Other bookmarks",
                    "children": [{"type": "url", "name": "B", "url": "https://example.com/b"}]
                }
            }
        })
    }

    #[test]
    fn permission_errors_have_remediation() {
        let error = ScanError::PermissionDenied(PathBuf::from("/protected/Chrome"));
        assert!(error.remediation().is_some());
        assert!(error.to_string().contains("完全磁盘访问权限"));
    }

    #[test]
    fn reads_account_bookmarks_when_bookmarks_is_missing() {
        let root = tempfile::tempdir().expect("tempdir");
        fs::create_dir_all(root.path().join("Profile 17")).expect("profile");
        fs::write(
            root.path().join("Profile 17/AccountBookmarks"),
            serde_json::to_string(&profile_json()).expect("json"),
        )
        .expect("write account bookmarks");
        fs::write(
            root.path().join("Local State"),
            serde_json::json!({"profile":{"info_cache":{"Profile 17":{"name":"Account"}}}})
                .to_string(),
        )
        .expect("local state");

        let output = scan_root_full(root.path()).expect("scan");
        assert_eq!(output.entries.len(), 4);
        assert_eq!(output.report.profiles.len(), 1);
        assert_eq!(output.report.profiles[0].profile, "Profile 17");
        assert_eq!(output.report.profiles[0].bookmarks, 4);
        assert!(
            output
                .report
                .profile_inventory
                .iter()
                .any(|profile| profile.profile == "Profile 17"
                    && profile.status == "scanned"
                    && profile.included)
        );
    }

    #[test]
    fn merges_local_and_account_bookmarks() {
        let root = tempfile::tempdir().expect("tempdir");
        fs::create_dir_all(root.path().join("Default")).expect("profile");
        let local = serde_json::json!({"roots":{
            "bookmark_bar":{"type":"folder","name":"Bookmarks bar","children":[
                {"type":"url","name":"Local A","url":"https://example.com/a"},
                {"type":"folder","name":"Shared","children":[
                    {"type":"url","name":"Shared X","url":"https://example.com/x"}
                ]}
            ]}
        }});
        let account = serde_json::json!({"roots":{
            "bookmark_bar":{"type":"folder","name":"Bookmarks bar","children":[
                {"type":"url","name":"Account B","url":"https://example.com/b"},
                {"type":"folder","name":"Shared","children":[
                    {"type":"url","name":"Shared Y","url":"https://example.com/y"}
                ]}
            ]}
        }});
        fs::write(
            root.path().join("Default/Bookmarks"),
            serde_json::to_string(&local).expect("json"),
        )
        .expect("write local");
        fs::write(
            root.path().join("Default/AccountBookmarks"),
            serde_json::to_string(&account).expect("json"),
        )
        .expect("write account");

        let output = scan_root_full(root.path()).expect("scan");
        assert_eq!(output.report.total_bookmarks, 4);
        assert!(
            output.report.profiles[0]
                .folder_list
                .iter()
                .any(|folder| folder.path == ["Bookmarks bar", "Shared"] && folder.count == 2)
        );
    }

    #[test]
    fn scans_profiles_folders_and_duplicates() {
        let root = tempfile::tempdir().expect("tempdir");
        fs::create_dir_all(root.path().join("Default")).expect("profile");
        fs::create_dir_all(root.path().join("Profile 1")).expect("profile");
        fs::write(
            root.path().join("Default/Bookmarks"),
            serde_json::to_string(&profile_json()).expect("json"),
        )
        .expect("write");
        fs::write(
            root.path().join("Profile 1/Bookmarks"),
            serde_json::to_string(&profile_json()).expect("json"),
        )
        .expect("write");
        fs::create_dir_all(root.path().join("Empty Profile")).expect("empty profile");
        fs::write(
            root.path().join("Local State"),
            serde_json::json!({"profile":{"info_cache":{
                "Default":{"name":"Personal"},
                "Profile 1":{"name":"Work"},
                "Empty Profile":{"name":"Empty"},
                "Missing Profile":{"name":"Missing"}
            }}})
            .to_string(),
        )
        .expect("local state");

        let output = scan_root_full(root.path()).expect("scan");
        let report = &output.report;
        assert_eq!(output.entries.len(), 8);
        assert!(
            output
                .entries
                .iter()
                .any(|entry| entry.folder_path == ["Bookmarks bar", "Design"])
        );
        assert_eq!(report.profiles.len(), 2);
        assert_eq!(report.profile_inventory.len(), 4);
        assert!(report.profile_inventory.iter().any(|profile| {
            profile.profile == "Empty Profile"
                && profile.status == "no_bookmarks_file"
                && !profile.included
        }));
        assert!(report.profile_inventory.iter().any(|profile| {
            profile.profile == "Missing Profile" && profile.status == "missing_directory"
        }));
        assert_eq!(report.total_bookmarks, 8);
        assert_eq!(report.unique_urls, 3);
        assert_eq!(report.duplicate_url_groups, 3);
        assert_eq!(report.duplicate_occurrences, 8);
        assert_eq!(report.protocols.get("https"), Some(&6));
        assert_eq!(report.protocols.get("javascript"), Some(&2));
        assert!(report.flagged_protocols.contains(&"javascript".to_owned()));
        let default = report
            .profiles
            .iter()
            .find(|profile| profile.profile == "Default")
            .expect("default");
        assert_eq!(default.display_name.as_deref(), Some("Personal"));
        assert_eq!(default.bookmarks, 4);
        assert_eq!(default.folders, 3);
        assert!(
            default
                .folder_list
                .iter()
                .any(|folder| folder.path == ["Bookmarks bar", "Design"] && folder.count == 2)
        );
    }
}
