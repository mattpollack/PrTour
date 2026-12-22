//! A review in progress, kept on disk so closing the window loses nothing:
//! pending comments, the summary and verdict, dismissed suggestions and the
//! question threads.
//!
//! One file per PR and commit: after a push the old tour can still be open
//! next to the new one, and they must not overwrite each other. Reviews left
//! on earlier commits are found with [`earlier`]. Each place records enough to
//! be recognised again (the line's text, the stop's title).

use std::{
    io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::github::PrRef;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pending {
    /// The head commit the review was being written against.
    pub head: String,
    pub comments: Vec<Comment>,
    pub summary: String,
    /// GitHub's name for the verdict (`APPROVE`, …); empty for the default.
    pub verdict: String,
    /// Keys of the suggestions that were dismissed.
    pub dismissed: Vec<String>,
    pub threads: Vec<Thread>,
}

/// Where a comment or thread is attached.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum Place {
    #[default]
    Overview,
    /// By title: stop numbers change when a tour is rebuilt.
    Stop { title: String },
    /// `old` is the side of the diff; `text` is the line as it was then.
    Line { path: String, old: bool, line: u32, text: String },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Comment {
    pub place: Place,
    pub body: String,
    /// Key of the suggestion this came from, if any.
    pub suggestion: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Thread {
    pub place: Place,
    pub turns: Vec<Turn>,
    /// Claude's session for follow-ups, and the directory it can be resumed in.
    pub session: Option<String>,
    pub cwd: Option<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Turn {
    pub question: String,
    pub answer: String,
    /// False if the app closed while Claude was still answering.
    pub done: bool,
}

impl Pending {
    /// Nothing the reviewer would miss. The commit alone does not count.
    pub fn is_empty(&self) -> bool {
        let Pending { head: _, comments, summary, verdict, dismissed, threads } = self;
        comments.is_empty() && summary.is_empty() && verdict.is_empty() && dismissed.is_empty() && threads.is_empty()
    }
}

/// `reviews/<owner>/<repo>/<number>`. Directories, because joining with a dash
/// would give `a-b/c` and `a/b-c` the same name.
fn dir_in(root: &Path, pr: &PrRef) -> io::Result<PathBuf> {
    // GitHub names ignore case.
    let (owner, repo) = (plain(&pr.owner)?.to_lowercase(), plain(&pr.repo)?.to_lowercase());
    Ok(root.join("reviews").join(owner).join(repo).join(pr.number.to_string()))
}

fn path_in(root: &Path, pr: &PrRef, head: &str) -> io::Result<PathBuf> {
    Ok(dir_in(root, pr)?.join(format!("{}.json", plain(head)?)))
}

/// Refuse anything that would not be a single path component.
fn plain(s: &str) -> io::Result<&str> {
    if s.is_empty() || s == "." || s == ".." || s.contains(['/', '\\', '\0']) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("not usable in a file name: {s:?}")));
    }
    Ok(s)
}

/// The review saved for this commit. `InvalidData` means the file could not be
/// understood and was moved aside, so saving again is safe; after any other
/// error it is not.
pub fn load(root: &Path, pr: &PrRef, head: &str) -> io::Result<Option<Pending>> {
    let path = path_in(root, pr, head)?;
    let raw = match std::fs::read(&path) {
        Ok(raw) => raw,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    match serde_json::from_slice(&raw) {
        Ok(pending) => Ok(Some(pending)),
        Err(err) => {
            // Move it aside: the next save must not overwrite someone's comments.
            let aside = path.with_extension("unreadable");
            std::fs::rename(&path, &aside).map_err(|e| io::Error::other(format!("{err}; {e}")))?;
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("the saved review could not be read ({err}); it was kept as {}", aside.display()),
            ))
        }
    }
}

/// Reviews left unfinished on other commits of this PR, newest first. Only
/// those with something written for the author.
pub fn earlier(root: &Path, pr: &PrRef, head: &str) -> Vec<Pending> {
    let Ok(files) = dir_in(root, pr).and_then(std::fs::read_dir) else { return Vec::new() };
    let mut found: Vec<_> = files
        .flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e == "json"))
        .filter_map(|f| {
            let pending: Pending = serde_json::from_slice(&std::fs::read(f.path()).ok()?).ok()?;
            Some((f.metadata().and_then(|m| m.modified()).ok(), pending))
        })
        .filter(|(_, p)| p.head != head && !(p.comments.is_empty() && p.summary.is_empty()))
        .collect();
    found.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    found.into_iter().map(|(_, p)| p).collect()
}

/// Replaces the file in one step, so a crash leaves the old or the new review,
/// never half of one. An empty review removes the file.
pub fn save(root: &Path, pr: &PrRef, pending: &Pending) -> io::Result<()> {
    let path = path_in(root, pr, &pending.head)?;
    if pending.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        };
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let partial = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&partial, serde_json::to_vec_pretty(pending)?)?;
    std::fs::rename(&partial, &path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(owner: &str, repo: &str) -> PrRef {
        PrRef { owner: owner.into(), repo: repo.into(), number: 7 }
    }

    /// A fresh directory per test; tests run in parallel.
    fn root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pr-tour-pending-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn sample() -> Pending {
        Pending {
            head: "abc".into(),
            comments: vec![
                Comment {
                    place: Place::Line { path: "a.rs".into(), old: true, line: 3, text: "let x;".into() },
                    body: "Why?".into(),
                    suggestion: Some("k".into()),
                },
                Comment { place: Place::Stop { title: "Core".into() }, body: "Hm".into(), suggestion: None },
            ],
            summary: "Nearly".into(),
            verdict: "REQUEST_CHANGES".into(),
            dismissed: vec!["d".into()],
            threads: vec![Thread {
                place: Place::Overview,
                turns: vec![Turn { question: "q".into(), answer: "par".into(), done: false }],
                session: Some("s".into()),
                cwd: Some("/x".into()),
            }],
        }
    }

    #[test]
    fn a_review_survives_and_an_empty_one_leaves_no_file() {
        let (root, pr) = (root("roundtrip"), pr("Acme", "api"));
        assert_eq!(load(&root, &pr, "abc").unwrap(), None);
        save(&root, &pr, &sample()).unwrap();
        assert_eq!(load(&root, &pr, "abc").unwrap(), Some(sample()));
        let dir = path_in(&root, &pr, "abc").unwrap().parent().unwrap().to_path_buf();
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no temporary file left");

        let empty = Pending { head: "abc".into(), ..Default::default() };
        save(&root, &pr, &empty).unwrap();
        assert_eq!(load(&root, &pr, "abc").unwrap(), None);
        save(&root, &pr, &empty).unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_unreadable_review_is_kept_aside() {
        let (root, pr) = (root("broken"), pr("acme", "api"));
        let path = path_in(&root, &pr, "abc").unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{ \"summary\": \"half").unwrap();
        assert!(load(&root, &pr, "abc").is_err());
        save(&root, &pr, &sample()).unwrap();
        let aside = std::fs::read_to_string(path.with_extension("unreadable")).unwrap();
        assert!(aside.contains("half"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn older_files_load_and_repositories_do_not_collide() {
        let old: Pending = serde_json::from_str(r#"{ "comments": [{ "body": "x" }] }"#).unwrap();
        assert_eq!(old.comments[0].place, Place::Overview);
        let root = Path::new("/r");
        assert_ne!(path_in(root, &pr("a-b", "c"), "abc").unwrap(), path_in(root, &pr("a", "b-c"), "abc").unwrap());
        assert_eq!(path_in(root, &pr("Acme", "API"), "abc").unwrap(), path_in(root, &pr("acme", "api"), "abc").unwrap());
        assert!(path_in(root, &pr("..", "x"), "abc").is_err());
        assert!(path_in(root, &pr("x", ".."), "abc").is_err());
        assert!(path_in(root, &pr("x", "y"), "../z").is_err());
    }

    #[test]
    fn unfinished_reviews_of_other_commits_are_found() {
        let (root, pr) = (root("earlier"), pr("acme", "api"));
        assert!(earlier(&root, &pr, "new").is_empty());
        save(&root, &pr, &sample()).unwrap();
        // Dismissing a suggestion is not something to carry forward.
        save(&root, &pr, &Pending { head: "mid".into(), dismissed: vec!["d".into()], ..Default::default() }).unwrap();
        assert_eq!(earlier(&root, &pr, "new"), vec![sample()]);
        assert!(earlier(&root, &pr, "abc").is_empty(), "its own commit is not earlier");
        std::fs::remove_dir_all(root).unwrap();
    }
}
