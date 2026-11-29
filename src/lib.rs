#[doc(hidden)]
pub mod practice_examples;

use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Component, Path, PathBuf},
};
include!(concat!(env!("OUT_DIR"), "/bundle.rs"));

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid embedded skill bundle")]
    Bundle,
    #[error("unknown skill or guide")]
    Unknown,
    #[error("source must be an existing directory")]
    Source,
    #[error("output must be new, with an existing parent, and separate from source")]
    Destination,
    #[error("could not write migration workspace")]
    Write,
}
#[derive(Serialize, Deserialize)]
pub struct Catalog {
    pub schema_version: u32,
    pub skills: Vec<Skill>,
}
#[derive(Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub kind: String,
    pub requires: Vec<String>,
    pub description: String,
}
pub fn content(path: &str) -> Result<&'static str, Error> {
    FILES
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, text)| *text)
        .ok_or(Error::Unknown)
}
pub fn catalog() -> Result<Catalog, Error> {
    serde_json::from_str(content("skills.json")?).map_err(|_| Error::Bundle)
}
fn validate_graph(catalog: &Catalog) -> Result<(), Error> {
    let mut names = HashSet::new();
    for skill in &catalog.skills {
        if !names.insert(skill.name.as_str())
            || skill.description.is_empty()
            || !matches!(skill.kind.as_str(), "workflow" | "stage" | "practice")
        {
            return Err(Error::Bundle);
        }
    }
    let mut done = HashSet::new();
    loop {
        let before = done.len();
        for skill in &catalog.skills {
            if skill.requires.iter().all(|r| done.contains(r.as_str())) {
                done.insert(skill.name.as_str());
            }
        }
        if done.len() == names.len() {
            return Ok(());
        }
        if done.len() == before {
            return Err(Error::Bundle);
        }
    }
}
fn normalize(path: &Path) -> Option<PathBuf> {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(p) => result.push(p),
            Component::CurDir => {}
            Component::ParentDir => {
                if !result.pop() {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some(result)
}
/// Check graph prerequisites, skill identity/frontmatter and bundled local links.
pub fn validate() -> Result<usize, Error> {
    let catalog = catalog()?;
    if catalog.schema_version != 1 || catalog.skills.is_empty() {
        return Err(Error::Bundle);
    }
    validate_graph(&catalog)?;
    for skill in &catalog.skills {
        let path = format!("skills/{}/SKILL.md", skill.name);
        let text = content(&path)?;
        if !text.starts_with(&format!("---\nname: {}\ndescription: ", skill.name))
            || !text.contains("\n---\n")
        {
            return Err(Error::Bundle);
        }
    }
    for (path, text) in FILES.iter().filter(|(p, _)| p.ends_with(".md")) {
        for part in text.split("](").skip(1) {
            let link = part.split(')').next().ok_or(Error::Bundle)?;
            if link.contains("://") || link.starts_with('#') || link.starts_with("mailto:") {
                continue;
            }
            let link = link.split('#').next().unwrap();
            let path = normalize(&Path::new(path).parent().ok_or(Error::Bundle)?.join(link))
                .ok_or(Error::Bundle)?;
            content(path.to_str().ok_or(Error::Bundle)?)?;
        }
    }
    Ok(catalog.skills.len())
}
#[derive(Serialize)]
pub struct Initialized {
    pub schema_version: u32,
    pub source: PathBuf,
    pub source_revision: Option<String>,
    pub language: String,
    pub state: &'static str,
    pub code_converted: bool,
    pub entry_skill: &'static str,
}
pub fn initialize(source: &Path, output: &Path, language: &str) -> Result<Initialized, Error> {
    content(&format!("guides/languages/{language}.md"))?;
    validate()?;
    let source = fs::canonicalize(source).map_err(|_| Error::Source)?;
    if !source.is_dir() {
        return Err(Error::Source);
    }
    if fs::symlink_metadata(output).is_ok() {
        return Err(Error::Destination);
    }
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = fs::canonicalize(parent).map_err(|_| Error::Destination)?;
    let output = parent.join(output.file_name().ok_or(Error::Destination)?);
    if output.starts_with(&source) || source.starts_with(&output) {
        return Err(Error::Destination);
    }
    let stage = tempfile::Builder::new()
        .prefix(".rewrite-in-rust-")
        .tempdir_in(&parent)
        .map_err(|_| Error::Write)?;
    for (path, text) in FILES {
        let path = if let Some(name) = path.strip_prefix("templates/arf/") {
            stage.path().join(".arf").join(name)
        } else if let Some(name) = path.strip_prefix("templates/") {
            stage.path().join("artifacts").join(name)
        } else {
            stage.path().join(path)
        };
        fs::create_dir_all(path.parent().ok_or(Error::Write)?).map_err(|_| Error::Write)?;
        fs::write(path, text).map_err(|_| Error::Write)?;
    }
    let state = Initialized {
        schema_version: 1,
        source,
        source_revision: None,
        language: language.into(),
        state: "not_started",
        code_converted: false,
        entry_skill: "skills/rewrite-in-rust/SKILL.md",
    };
    fs::write(
        stage.path().join("migration.json"),
        serde_json::to_vec_pretty(&state).map_err(|_| Error::Write)?,
    )
    .map_err(|_| Error::Write)?;
    fs::write(
        stage.path().join("AGENTS.md"),
        concat!(
            "# Rust migration workspace\n\n",
            "Read migration.json for the source path and language, then start with\n",
            "skills/rewrite-in-rust/SKILL.md. Read source repository instructions too.\n",
            "Artifacts start pending: initialization has not inspected or converted code.\n",
            "Author plans in .arf/specs/ and .arf/roadmap.arf using guides/arf-format.md.\n",
            "Validate with arf check; do not create a branch/worktree for .arf storage.\n",
            "Record the source baseline before implementation. Keep Rust implementation\n",
            "under rust/ here unless the user chooses another layout. Preserve the original.\n",
            "Do not deploy, publish or mutate external services without authorization.\n"
        ),
    )
    .map_err(|_| Error::Write)?;
    fs::create_dir(&output).map_err(|_| Error::Destination)?;
    let installed = (|| {
        for entry in fs::read_dir(stage.path()).map_err(|_| Error::Write)? {
            let entry = entry.map_err(|_| Error::Write)?;
            fs::rename(entry.path(), output.join(entry.file_name())).map_err(|_| Error::Write)?;
        }
        Ok(())
    })();
    if installed.is_err() {
        let _ = fs::remove_dir_all(&output);
    }
    installed?;
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundle_links_and_dependencies_are_valid() {
        assert!(validate().unwrap() >= 10);
    }
    #[test]
    fn malformed_graphs_fail() {
        let mut graph = catalog().unwrap();
        graph.skills[0].requires.push("missing".into());
        assert!(validate_graph(&graph).is_err());
        graph.skills[0].requires = vec!["rir-cutover".into()];
        assert!(validate_graph(&graph).is_err());
    }
    #[test]
    fn initializes_without_touching_source_and_refuses_overwrite_or_nested_output() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("original");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("keep.py"), "original content").unwrap();
        let output = tmp.path().join("migration");
        let result = initialize(&source, &output, "python").unwrap();
        assert!(!result.code_converted);
        assert!(result.source_revision.is_none());
        assert!(output.join("skills/rewrite-in-rust/SKILL.md").is_file());
        assert!(output.join("artifacts/contracts.md").is_file());
        assert!(output.join(".arf/roadmap.arf").is_file());
        assert!(output.join(".arf/specs/migration.arf").is_file());
        assert!(!output.join(".arf/.git").exists());
        assert_eq!(
            fs::read_to_string(source.join("keep.py")).unwrap(),
            "original content"
        );
        assert_eq!(fs::read_dir(&source).unwrap().count(), 1);
        assert!(matches!(
            initialize(&source, &output, "python"),
            Err(Error::Destination)
        ));
        assert!(matches!(
            initialize(&source, &source.join("nested"), "python"),
            Err(Error::Destination)
        ));
        assert!(initialize(&source, &tmp.path().join("bad"), "../python").is_err());
        assert!(!tmp.path().join("bad").exists());
    }
    #[cfg(unix)]
    #[test]
    fn refuses_symlink_destination() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("source");
        fs::create_dir(&source).unwrap();
        let output = tmp.path().join("link");
        std::os::unix::fs::symlink(tmp.path().join("missing"), &output).unwrap();
        assert!(matches!(
            initialize(&source, &output, "go"),
            Err(Error::Destination)
        ));
    }
}
