use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

static NEXT: AtomicU32 = AtomicU32::new(0);

/// Throwaway repository tree, deleted on drop.
pub struct TestRepo {
    root: PathBuf,
}

impl TestRepo {
    pub fn new() -> Self {
        Self::at(std::env::temp_dir().join(format!(
            "xtask-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )))
    }

    /// Clears `root` first: a killed run leaves its tree behind, and
    /// process ids get reused.
    pub fn at(root: PathBuf) -> Self {
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn write(&self, relative: &str, content: &str) {
        let path = self.root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    pub fn append(&self, relative: &str, content: &str) {
        let path = self.root.join(relative);
        let existing = std::fs::read_to_string(&path).unwrap();
        std::fs::write(path, existing + content).unwrap();
    }

    /// Replaces `from`, which must be present, in the file at `relative`.
    pub fn replace(&self, relative: &str, from: &str, to: &str) {
        let path = self.root.join(relative);
        let existing = std::fs::read_to_string(&path).unwrap();
        assert!(existing.contains(from), "{relative} lacks {from:?}");
        std::fs::write(path, existing.replace(from, to)).unwrap();
    }

    /// Copies `relative`, a file or a directory tree, from the real repository.
    pub fn copy_from_repository(&self, relative: &str) {
        copy_tree(&repository_root().join(relative), &self.root.join(relative));
    }
}

pub fn repository_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

const XTASK_STUB_MANIFEST: &str = "[package]\nname = \"xtask\"\nversion = \"0.0.0\"\n\
        edition.workspace = true\npublish.workspace = true\n\n[lints]\nworkspace = true\n";

/// A copy of the real workspace manifest, toolchain file and crates, with
/// a dependency-free `xtask` stub so the copy builds offline.
pub fn scratch_workspace() -> TestRepo {
    let repo = TestRepo::new();
    for path in ["Cargo.toml", "rust-toolchain.toml", "crates"] {
        repo.copy_from_repository(path);
    }
    repo.write("xtask/Cargo.toml", XTASK_STUB_MANIFEST);
    repo.write("xtask/src/main.rs", "fn main() {}\n");
    repo
}

fn copy_tree(from: &Path, to: &Path) {
    if from.is_dir() {
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            copy_tree(&entry.path(), &to.join(entry.file_name()));
        }
    } else {
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(from, to).unwrap();
    }
}

/// Isolates a command from the user's git config, which may set
/// `core.hooksPath` or signing, and from the git variables of a calling hook.
pub fn isolate_git(command: &mut Command) -> &mut Command {
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "xtask test")
        .env("GIT_AUTHOR_EMAIL", "xtask@test.invalid")
        .env("GIT_COMMITTER_NAME", "xtask test")
        .env("GIT_COMMITTER_EMAIL", "xtask@test.invalid")
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
}

/// Runs git in `repo`, isolated.
pub fn git(repo: &TestRepo, args: &[&str]) -> Output {
    isolate_git(&mut Command::new("git"))
        .args(args)
        .current_dir(repo.root())
        .output()
        .unwrap()
}

/// Runs git in `repo` and fails the test if git fails.
pub fn git_ok(repo: &TestRepo, args: &[&str]) {
    let output = git(repo, args);
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

impl Drop for TestRepo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub fn lines(count: usize) -> String {
    "line\n".repeat(count)
}
