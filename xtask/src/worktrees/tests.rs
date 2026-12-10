//! Tests of the worktree check. The repository tests build a temporary repository with a bare `origin`.

use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use super::inspect::{Entry, Listing, State, inspect};
use super::pulls::PullRequests;
use super::{WorktreesError, remove_merged};
use crate::test_support::TempDir;

/// The linked worktrees of the template; copies have both link files written afresh by
/// `relink_worktrees`, because the temporary root can be spelled differently (a short 8.3 name
/// on Windows, a symlink) from what git stores.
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
            append_config(&origin.join("config"), BARE_QUIET_CONFIG);
        }
        git(fixture.path(), &["init", "-q", "-b", "main", "repo"]);
        append_config(&fixture.repo().join(".git/config"), REPO_QUIET_CONFIG);
        commit(&fixture.repo(), "README.md");
        if with_origin {
            let origin_url = slashed(&fixture.origin());
            git(&fixture.repo(), &["remote", "add", "origin", &origin_url]);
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

/// No automatic `gc`, detached maintenance or commit signing in fixture git calls.
const QUIET_GIT: [&str; 10] = [
    "-c",
    "gc.auto=0",
    "-c",
    "gc.autoDetach=false",
    "-c",
    "maintenance.auto=false",
    "-c",
    "maintenance.autoDetach=false",
    "-c",
    "commit.gpgsign=false",
];

const NULL_CONFIG: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };

/// Persisted in `origin.git/config`: `git push` unsets `GIT_CONFIG_PARAMETERS` before invoking
/// `git-receive-pack`, so CLI `-c` flags alone do not stop detached maintenance in the bare remote.
const BARE_QUIET_CONFIG: &str = "\
[gc]\n\
\tauto = 0\n\
\tautoDetach = false\n\
[maintenance]\n\
\tauto = false\n\
\tautoDetach = false\n\
[receive]\n\
\tautogc = false\n";

/// Persisted in `repo/.git/config` so both test setup and the production `git` calls under test
/// share the test identity and never spawn detached maintenance or fsmonitor daemons.
const REPO_QUIET_CONFIG: &str = "\
[user]\n\
\tname = Test\n\
\temail = test@example.invalid\n\
[commit]\n\
\tgpgsign = false\n\
[core]\n\
\tfsmonitor = false\n\
[gc]\n\
\tauto = 0\n\
\tautoDetach = false\n\
[maintenance]\n\
\tauto = false\n\
\tautoDetach = false\n";

fn append_config(config_path: &Path, section: &str) {
    let mut file = OpenOptions::new()
        .append(true)
        .open(config_path)
        .expect("open git config");
    file.write_all(section.as_bytes())
        .expect("append git config");
}

fn git(dir: &Path, args: &[&str]) {
    let _ = git_stdout(dir, args);
}

fn git_stdout(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", NULL_CONFIG)
        .args(QUIET_GIT)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 output")
}

/// The value of `key` stored in the config file itself: `--file` reads that file only, so the
/// `-c` overrides every fixture command passes cannot supply it.
fn persisted(config: &Path, key: &str) -> String {
    let file = config.to_string_lossy();
    let dir = config.parent().expect("a config file has a folder");
    git_stdout(dir, &["config", "--file", &file, "--get", key])
        .trim()
        .to_owned()
}

fn commit(dir: &Path, file: &str) {
    fs::write(dir.join(file), format!("{file}\n")).expect("write a file");
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", file]);
}

fn template_fixture() -> &'static Fixture {
    static TEMPLATE: OnceLock<Fixture> = OnceLock::new();
    TEMPLATE.get_or_init(build_template)
}

/// `wt-ancestor` is merged with a merge commit, `wt-squash` with a squash merge and a deleted upstream,
/// `wt-open` is still open and `wt-fresh` was never pushed, so it is an ancestor of `main` yet open.
fn set_up(name: &str) -> Fixture {
    let template = template_fixture();
    let base = TempDir::new(&format!("worktrees-{name}"));
    copy_dir_all(template.path(), base.path());
    relink_worktrees(base.path());
    let fixture = Fixture { base };
    let origin_url = slashed(&fixture.origin());
    git(
        &fixture.repo(),
        &["remote", "set-url", "origin", &origin_url],
    );
    fixture
}

/// Writes both links of every copied worktree afresh, pointing at the copy. Rewriting the old text is not enough,
/// because git may store the template under another spelling of the same folder (a Windows short name, a symlink),
/// and `git worktree repair` would follow such a link and rewrite the template's own files while a parallel test
/// copies them. Git names the admin folder of a worktree after the worktree folder.
fn relink_worktrees(copy: &Path) {
    for folder in WORKTREES {
        let worktree = copy.join(folder);
        let admin = copy.join("repo/.git/worktrees").join(folder);
        fs::write(
            worktree.join(".git"),
            format!("gitdir: {}\n", slashed(&admin)),
        )
        .expect("write the worktree link");
        fs::write(
            admin.join("gitdir"),
            format!("{}\n", slashed(&worktree.join(".git"))),
        )
        .expect("write the admin link");
    }
}

fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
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
    let fetch_head = repo.join(".git/FETCH_HEAD");
    if fetch_head.exists() {
        fs::remove_file(&fetch_head).expect("remove template FETCH_HEAD");
    }
    fixture
}

fn copy_dir_all(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create target dir");
    let entries = fs::read_dir(src)
        .unwrap_or_else(|error| panic!("read template dir `{}`: {error}", src.display()));
    for entry in entries {
        let entry = entry.expect("dir entry");
        let source = entry.path();
        let target = dst.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_dir_all(&source, &target);
        } else {
            fs::copy(&source, &target).unwrap_or_else(|error| {
                panic!("copy template file `{}`: {error}", source.display())
            });
        }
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
    let text = git_stdout(repo, &["worktree", "list", "--porcelain"]);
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

#[test]
fn copied_fixture_relinks_origin_and_worktrees_away_from_template() {
    let template = template_fixture();
    let fixture = set_up("isolated");
    let template_name = template
        .path()
        .file_name()
        .expect("template folder name")
        .to_string_lossy();

    let origin_url = git_stdout(&fixture.repo(), &["remote", "get-url", "origin"]);
    fixture.feature("feat/isolated-probe", "wt-isolated-probe");

    assert_eq!(origin_url.trim(), slashed(&fixture.origin()));
    for folder in WORKTREES {
        let worktree_link =
            fs::read_to_string(fixture.path().join(folder).join(".git")).expect("read .git link");
        let admin_link = fs::read_to_string(
            fixture
                .path()
                .join("repo/.git/worktrees")
                .join(folder)
                .join("gitdir"),
        )
        .expect("read gitdir link");
        assert!(
            !worktree_link.contains(template_name.as_ref()),
            "{folder}/.git still names the template: {worktree_link}"
        );
        assert!(
            !admin_link.contains(template_name.as_ref()),
            "worktrees/{folder}/gitdir still names the template: {admin_link}"
        );
    }
    assert!(
        fixture
            .origin()
            .join("refs/heads/feat/isolated-probe")
            .exists(),
        "pushing from a copy must write into the copy's own origin"
    );
    assert!(
        !template
            .origin()
            .join("refs/heads/feat/isolated-probe")
            .exists(),
        "pushing from a copy must never write into the template origin"
    );
}

#[test]
fn template_repos_persist_disabled_background_maintenance() {
    let template = template_fixture();
    let common = [
        ("gc.auto", "0"),
        ("gc.autoDetach", "false"),
        ("maintenance.auto", "false"),
        ("maintenance.autoDetach", "false"),
    ];

    let origin_config = template.origin().join("config");
    let repo_config = template.repo().join(".git/config");

    for (key, expected) in common {
        assert_eq!(
            persisted(&origin_config, key),
            expected,
            "template origin.git config {key}"
        );
        assert_eq!(
            persisted(&repo_config, key),
            expected,
            "template repo config {key}"
        );
    }
    assert_eq!(
        persisted(&origin_config, "receive.autogc"),
        "false",
        "template origin.git config receive.autogc"
    );
    assert!(
        !template.repo().join(".git/FETCH_HEAD").exists(),
        "template FETCH_HEAD should be removed after build"
    );
}
