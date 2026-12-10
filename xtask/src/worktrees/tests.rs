//! Tests of the worktree check. The repository tests build a temporary repository with a bare `origin`.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use super::inspect::{Entry, Listing, State, inspect};
use super::pulls::PullRequests;
use super::{WorktreesError, remove_merged};
use crate::test_support::TempDir;

/// The linked worktrees of the template; copies are reconnected with `git worktree repair`, because
/// the temporary root can be spelled differently (a short 8.3 name on Windows) from what git stores.
const WORKTREES: [&str; 4] = ["wt-ancestor", "wt-squash", "wt-open", "wt-fresh"];

struct NoPulls;

impl PullRequests for NoPulls {
    fn finished(&self, _root: &Path, _branch: &str) -> bool {
        false
    }
}

struct Finished(&'static str);

impl PullRequests for Finished {
    fn finished(&self, _root: &Path, branch: &str) -> bool {
        branch == self.0
    }
}

struct Fixture {
    base: TempDir,
}

impl Fixture {
    fn new(name: &str, with_origin: bool) -> Self {
        let base = TempDir::new(&format!("worktrees-{name}"));
        let fixture = Self { base };
        if with_origin {
            let origin = fixture.origin();
            git(
                fixture.path(),
                &["init", "-q", "--bare", "-b", "main", text(&origin)],
            );
        }
        git(fixture.path(), &["init", "-q", "-b", "main", "repo"]);
        git(&fixture.repo(), &["config", "user.name", "Test"]);
        git(
            &fixture.repo(),
            &["config", "user.email", "test@example.invalid"],
        );
        commit(&fixture.repo(), "README.md");
        if with_origin {
            git(
                &fixture.repo(),
                &["remote", "add", "origin", text(&fixture.origin())],
            );
            git(&fixture.repo(), &["push", "-q", "-u", "origin", "main"]);
        }
        fixture
    }

    fn path(&self) -> &Path {
        self.base.path()
    }

    fn repo(&self) -> PathBuf {
        self.base.path().join("repo")
    }

    fn origin(&self) -> PathBuf {
        self.base.path().join("origin.git")
    }

    /// A worktree beside the repository on a new branch from `main`, with one commit pushed upstream.
    fn feature(&self, branch: &str, folder: &str) -> PathBuf {
        let path = self.base.path().join(folder);
        git(
            &self.repo(),
            &["worktree", "add", "-q", "-b", branch, text(&path), "main"],
        );
        commit(&path, &format!("{folder}.txt"));
        git(&path, &["push", "-q", "-u", "origin", branch]);
        path
    }
}

fn text(path: &Path) -> &str {
    path.to_str().expect("the temporary path is UTF-8")
}

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn commit(dir: &Path, file: &str) {
    fs::write(dir.join(file), format!("{file}\n")).expect("write a file");
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", file]);
}

/// `wt-ancestor` is merged with a merge commit, `wt-squash` with a squash merge and a deleted upstream,
/// `wt-open` is still open and `wt-fresh` was never pushed, so it is an ancestor of `main` yet open.
fn set_up(name: &str) -> Fixture {
    static TEMPLATE: OnceLock<Fixture> = OnceLock::new();
    let template = TEMPLATE.get_or_init(build_template);
    let base = TempDir::new(&format!("worktrees-{name}"));
    copy_dir_all(template.path(), base.path());
    rewrite_path(
        &base.path().join("repo/.git/config"),
        template.path(),
        base.path(),
    );
    relink_worktrees(template.path(), base.path());
    Fixture { base }
}

/// Points both links of every copied worktree at the copy. `git worktree repair` would follow a link that still
/// names the template and rewrite the template's own `gitdir` file, which a parallel test may be copying at that
/// moment, so the copy is relinked by hand and git never touches the template.
fn relink_worktrees(template: &Path, copy: &Path) {
    let (template_real, copy_real) = (git_path(template), git_path(copy));
    let relink = |file: &Path| {
        rewrite_path(file, template, copy);
        rewrite_path(file, &template_real, &copy_real);
        let link = fs::read_to_string(file).expect("read a worktree link");
        assert!(
            !link.contains(text(&template_real)) && !link.contains(text(template)),
            "{} still names the template: {link}",
            file.display()
        );
    };
    for folder in WORKTREES {
        relink(&copy.join(folder).join(".git"));
    }
    let admin = copy.join("repo/.git/worktrees");
    for entry in fs::read_dir(&admin).expect("read the worktree admin folder") {
        relink(&entry.expect("worktree admin entry").path().join("gitdir"));
    }
}

/// The path as git stores it: resolved through symlinks (a temp folder under `/var` on macOS is `/private/var`) and
/// without the `\\?\` prefix that `canonicalize` adds on Windows.
fn git_path(path: &Path) -> PathBuf {
    let real = fs::canonicalize(path).expect("canonicalize a temporary path");
    let shown = real.to_string_lossy();
    PathBuf::from(shown.strip_prefix(r"\\?\").unwrap_or(&shown).to_owned())
}

fn build_template() -> Fixture {
    let fixture = Fixture::new("template", true);
    fixture.feature("feat/ancestor", "wt-ancestor");
    fixture.feature("feat/squash", "wt-squash");
    fixture.feature("feat/open", "wt-open");
    git(
        &fixture.repo(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feat/fresh",
            text(&fixture.path().join("wt-fresh")),
            "main",
        ],
    );
    let repo = fixture.repo();
    git(
        &repo,
        &["merge", "-q", "--no-ff", "-m", "merge", "feat/ancestor"],
    );
    git(&repo, &["merge", "-q", "--squash", "feat/squash"]);
    git(&repo, &["commit", "-q", "-m", "squash feat/squash"]);
    git(&repo, &["push", "-q", "origin", "main"]);
    git(&repo, &["push", "-q", "origin", "--delete", "feat/squash"]);
    git(&repo, &["fetch", "-q", "--prune", "origin"]);
    fixture
}

fn copy_dir_all(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create target dir");
    for entry in fs::read_dir(src).expect("read template dir") {
        let entry = entry.expect("dir entry");
        let target = dst.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_dir_all(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy template file");
        }
    }
}

fn rewrite_path(file: &Path, from: &Path, to: &Path) {
    let from_slash = from.to_string_lossy().replace('\\', "/");
    let to_slash = to.to_string_lossy().replace('\\', "/");
    let from_native = from.to_string_lossy();
    let to_native = to.to_string_lossy();
    let text = fs::read_to_string(file).expect("read git metadata file");
    let updated = text
        .replace(&from_slash, &to_slash)
        .replace(from_native.as_ref(), to_native.as_ref());
    if updated != text {
        fs::write(file, updated).expect("write git metadata file");
    }
}

fn find<'a>(listing: &'a Listing, folder: &str) -> &'a Entry {
    listing
        .entries
        .iter()
        .find(|entry| entry.path.file_name() == Some(OsStr::new(folder)))
        .expect("the worktree is listed")
}

fn is_listed(listing: &Listing, folder: &str) -> bool {
    listing
        .entries
        .iter()
        .any(|entry| entry.path.file_name() == Some(OsStr::new(folder)))
}

#[test]
fn states_follow_ancestry_deleted_upstream_and_open_branches() {
    let fixture = set_up("states");
    let listing = inspect(&fixture.repo(), &NoPulls).expect("inspect");
    assert_eq!(find(&listing, "repo").state, State::Main);
    assert_eq!(find(&listing, "wt-ancestor").state, State::Merged);
    assert_eq!(find(&listing, "wt-squash").state, State::Merged);
    assert_eq!(find(&listing, "wt-open").state, State::Open);
    assert_eq!(find(&listing, "wt-fresh").state, State::Open);
    assert!(listing.orphans.is_empty());
}

#[test]
fn closed_or_merged_pull_request_marks_a_branch_merged() {
    let fixture = set_up("pulls");
    let listing = inspect(&fixture.repo(), &Finished("feat/open")).expect("inspect");
    assert_eq!(find(&listing, "wt-open").state, State::Merged);
    assert!(find(&listing, "wt-open").is_removable());
}

#[test]
fn merged_worktree_with_changes_is_kept() {
    let fixture = set_up("dirty");
    fs::write(
        fixture.path().join("wt-ancestor").join("draft.txt"),
        "wip\n",
    )
    .expect("write");
    let listing = inspect(&fixture.repo(), &NoPulls).expect("inspect");
    let entry = find(&listing, "wt-ancestor");
    assert!(entry.dirty);
    assert!(!entry.is_removable());
    let failed = remove_merged(&fixture.repo(), &listing, false).expect("remove");
    assert_eq!(failed, 0);
    assert!(fixture.path().join("wt-ancestor").exists());
    assert!(!fixture.path().join("wt-squash").exists());
}

#[test]
fn remove_deletes_merged_worktrees_and_prunes_missing_folders() {
    let fixture = set_up("remove");
    fixture.feature("feat/vanished", "wt-vanished");
    fs::remove_dir_all(fixture.path().join("wt-vanished")).expect("delete the folder");
    let listing = inspect(&fixture.repo(), &NoPulls).expect("inspect");
    assert!(find(&listing, "wt-vanished").missing);

    let failed = remove_merged(&fixture.repo(), &listing, false).expect("remove");

    assert_eq!(failed, 0);
    assert!(!fixture.path().join("wt-ancestor").exists());
    assert!(!fixture.path().join("wt-squash").exists());
    assert!(fixture.path().join("wt-open").exists());
    let after = inspect(&fixture.repo(), &NoPulls).expect("inspect");
    assert!(!is_listed(&after, "wt-ancestor"));
    assert!(!is_listed(&after, "wt-vanished"));
    assert!(is_listed(&after, "wt-open"));
}

#[test]
fn unregistered_worktree_folders_are_orphans() {
    let fixture = Fixture::new("orphans", true);
    let repo = fixture.repo();
    let main = porcelain_main_path(&repo);
    let ghost = repo.join(".claude").join("worktrees").join("ghost");
    fs::create_dir_all(&ghost).expect("create the folder");
    let admin = format!("{main}/.git/worktrees/ghost");
    fs::write(ghost.join(".git"), format!("gitdir: {admin}\n")).expect("write the marker");
    let stray = fixture.path().join("stray");
    fs::create_dir_all(&stray).expect("create the folder");
    fs::write(stray.join(".git"), "gitdir: /nowhere/.git/worktrees/x\n").expect("write the marker");
    let plain = fixture.path().join("plain");
    fs::create_dir_all(plain.join(".git")).expect("create a repository folder");

    let listing = inspect(&repo, &NoPulls).expect("inspect");

    assert_eq!(listing.orphans.len(), 1);
    assert_eq!(listing.orphans[0].file_name(), Some(OsStr::new("ghost")));
}

fn porcelain_main_path(repo: &Path) -> String {
    let output = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(repo)
        .output()
        .expect("git starts");
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    let first = text.lines().next().expect("the main worktree is listed");
    first
        .strip_prefix("worktree ")
        .expect("the first line names the worktree")
        .replace('\\', "/")
}

#[test]
fn missing_origin_main_is_an_error() {
    let fixture = Fixture::new("no-origin", false);
    let error = inspect(&fixture.repo(), &NoPulls).expect_err("origin/main is needed");
    assert!(matches!(error, WorktreesError::NoOriginMain));
}
