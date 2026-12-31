//! Isolated tests for the shared font list and `fonts.ps1` / `fonts.sh`.
//!
//! Tests run only in temporary directories and, on Windows, a unique test-only
//! registry key under `HKCU:\Software\oXySol-FontTest-*`. Real user fonts and
//! the Windows Fonts key/GDI font table are never touched.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use super::TempPathGuard;
use super::name::{
    FONT_MANIFEST_PATH, UNIX_FONT_SCRIPT, WINDOWS_FONT_SCRIPT, font_manifest, parse_font_manifest,
};

pub(super) fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

pub(super) fn temp_dir(label: &str) -> TempPathGuard {
    let dir = std::env::temp_dir().join(format!("oxysol-font-test-{label}-{}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("clear temp dir");
    }
    fs::create_dir_all(&dir).expect("create temp dir");
    TempPathGuard(dir)
}

pub(super) fn copy_sh_lf(src: &Path, dst: &Path) {
    let sh_lf: Vec<u8> = fs::read(src)
        .expect("read shell script")
        .into_iter()
        .filter(|&b| b != b'\r')
        .collect();
    fs::write(dst, sh_lf).expect("write shell script");
}

fn stage_archive(root: &Path, font_bytes: &[u8]) {
    let fonts_dir = root.join("fonts");
    fs::create_dir_all(&fonts_dir).expect("create fonts dir");
    fs::copy(
        repo_root().join(FONT_MANIFEST_PATH),
        fonts_dir.join("fonts.tsv"),
    )
    .expect("manifest");
    for entry in font_manifest().expect("embedded manifest") {
        let dst = root.join(&entry.archive_path);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).expect("create font parent");
        }
        fs::write(&dst, font_bytes).expect("write font");
    }
    fs::copy(
        repo_root().join(WINDOWS_FONT_SCRIPT.0),
        root.join("fonts.ps1"),
    )
    .expect("fonts.ps1");
    copy_sh_lf(
        &repo_root().join(UNIX_FONT_SCRIPT.0),
        &root.join("fonts.sh"),
    );
}

pub(super) fn stage_repo(root: &Path, font_bytes: &[u8]) {
    let (pkg_dir, assets_dir) = (root.join("packaging/fonts"), root.join("assets/fonts"));
    fs::create_dir_all(&pkg_dir).expect("create packaging/fonts");
    fs::create_dir_all(&assets_dir).expect("create assets/fonts");
    fs::copy(
        repo_root().join(FONT_MANIFEST_PATH),
        pkg_dir.join("fonts.tsv"),
    )
    .expect("manifest");
    for entry in font_manifest().expect("embedded manifest") {
        let dst = root.join(&entry.source);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).expect("create font parent");
        }
        fs::write(&dst, font_bytes).expect("write font");
    }
    fs::copy(
        repo_root().join(WINDOWS_FONT_SCRIPT.0),
        pkg_dir.join("fonts.ps1"),
    )
    .expect("fonts.ps1");
    copy_sh_lf(
        &repo_root().join(UNIX_FONT_SCRIPT.0),
        &pkg_dir.join("fonts.sh"),
    );
}

pub(super) fn find_sh() -> Option<PathBuf> {
    if cfg!(windows) {
        let git_sh = PathBuf::from(r"C:\Program Files\Git\bin\sh.exe");
        git_sh.is_file().then_some(git_sh)
    } else {
        Some(PathBuf::from("sh"))
    }
}

fn write_stdin(mut writer: impl Write, text: &str) -> io::Result<()> {
    match writer.write_all(text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(error),
    }
}

pub(super) fn run_with_stdin(mut cmd: Command, stdin_text: Option<&str>) -> Output {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if stdin_text.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut child = cmd.spawn().expect("spawn process");
    if let Some(text) = stdin_text {
        write_stdin(child.stdin.take().expect("stdin"), text).expect("write stdin");
    }
    child.wait_with_output().expect("wait process")
}

#[test]
fn write_stdin_accepts_broken_pipe_and_keeps_other_errors() {
    struct FailWith(io::ErrorKind);
    impl Write for FailWith {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(self.0, "simulated write failure"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    assert!(write_stdin(FailWith(io::ErrorKind::BrokenPipe), "y\n").is_ok());
    let err = write_stdin(FailWith(io::ErrorKind::PermissionDenied), "y\n")
        .expect_err("non-BrokenPipe must fail");
    assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn run_with_stdin_keeps_exit_status_when_script_exits_early() {
    let Some(sh) = find_sh() else {
        return;
    };
    let mut cmd = Command::new(sh);
    cmd.args(["-c", "exit 7"]);
    let output = run_with_stdin(cmd, Some(&"y\n".repeat(100_000)));
    assert_eq!(output.status.code(), Some(7));
}

#[test]
fn font_manifest_lists_existing_files_and_rejects_bad_rows() {
    let root = repo_root();
    let entries = font_manifest().expect("embedded manifest");
    assert!(entries.len() >= 2, "expected at least Mono and Symbols");
    let files: Vec<&str> = entries.iter().map(|entry| entry.file.as_str()).collect();
    assert!(files.contains(&"oXySolMono-Regular.ttf"));
    assert!(files.contains(&"oXySolSymbols-Regular.ttf"));
    for entry in &entries {
        assert_eq!(entry.archive_path, format!("fonts/{}", entry.file));
        assert!(
            root.join(&entry.source).is_file(),
            "missing font source {}",
            entry.source
        );
    }
    assert!(root.join(WINDOWS_FONT_SCRIPT.0).is_file());
    assert!(root.join(UNIX_FONT_SCRIPT.0).is_file());

    for bad in [
        "",
        "only\tthree\tcols",
        "a.ttf\t\tReg\tsrc\tarch",
        "../evil.ttf\tFam\tReg\tsrc\tarch",
        "a.ttf\tFam\tReg\ts1\tp1\na.ttf\tFam2\tReg2\ts2\tp2\n",
    ] {
        assert!(
            parse_font_manifest(bad).is_err(),
            "expected error for {bad:?}"
        );
    }
}

#[cfg(windows)]
pub(super) mod windows_script {
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;

    pub(in crate::release) struct RegGuard(pub(in crate::release) String);

    impl RegGuard {
        pub(in crate::release) fn new(label: &str) -> Self {
            Self(format!(
                r"HKCU:\Software\oXySol-FontTest-{}-{label}",
                std::process::id()
            ))
        }
    }

    impl Drop for RegGuard {
        fn drop(&mut self) {
            let status = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    &format!(
                        "if (Test-Path -LiteralPath '{}') {{ Remove-Item -LiteralPath '{}' -Recurse -Force }}",
                        self.0, self.0
                    ),
                ])
                .status();
            if let Err(err) = status {
                eprintln!(
                    "warning: cannot remove test registry key `{}`: {err}",
                    self.0
                );
            }
        }
    }

    pub(in crate::release) fn ps(command: &str) -> Output {
        run_with_stdin(
            {
                let mut c = Command::new("powershell");
                c.args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-Command",
                    command,
                ]);
                c
            },
            None,
        )
    }

    pub(in crate::release) fn run_ps1(script: &Path, args: &[&str], stdin: Option<&str>) -> Output {
        let mut cmd = Command::new("powershell");
        cmd.args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &script.to_string_lossy(),
        ])
        .args(args);
        run_with_stdin(cmd, stdin)
    }

    pub(in crate::release) fn reg_has(key: &str, name: &str) -> bool {
        ps(&format!(
            "$p = Get-ItemProperty -LiteralPath '{key}' -ErrorAction SilentlyContinue; if ($null -ne $p -and $null -ne $p.PSObject.Properties['{name}']) {{ exit 0 }} else {{ exit 1 }}"
        ))
        .status
        .success()
    }

    #[test]
    fn ps1_install_replace_decline_remove_and_help() {
        let guard = temp_dir("ps1-flow");
        let reg = RegGuard::new("flow");
        let (stage, dest) = (guard.0.join("stage"), guard.0.join("dest"));
        let script = stage.join("fonts.ps1");
        let (dest_s, reg_s) = (dest.to_string_lossy().into_owned(), reg.0.clone());
        let entries = font_manifest().expect("embedded manifest");
        stage_archive(&stage, b"font-v1");

        let help = run_ps1(&script, &["-Help"], None);
        assert!(help.status.success());
        assert!(String::from_utf8_lossy(&help.stdout).contains("ExecutionPolicy Bypass"));

        let decline = run_ps1(
            &script,
            &[
                "install",
                "-DestDir",
                &dest_s,
                "-RegistryKey",
                &reg_s,
                "-NoBroadcast",
            ],
            Some("n\n"),
        );
        assert!(decline.status.success());
        let decline_out = String::from_utf8_lossy(&decline.stdout);
        for entry in &entries {
            assert!(decline_out.contains(&entry.family));
            assert!(!dest.join(&entry.file).exists());
            assert!(!reg_has(&reg_s, &entry.registry_name));
        }

        let install = run_ps1(
            &script,
            &[
                "install",
                "-Yes",
                "-DestDir",
                &dest_s,
                "-RegistryKey",
                &reg_s,
                "-NoBroadcast",
            ],
            None,
        );
        assert!(install.status.success());
        for entry in &entries {
            assert_eq!(fs::read(dest.join(&entry.file)).expect("v1"), b"font-v1");
            assert!(reg_has(&reg_s, &entry.registry_name));
        }

        let again = run_ps1(
            &script,
            &[
                "install",
                "-Yes",
                "-DestDir",
                &dest_s,
                "-RegistryKey",
                &reg_s,
                "-NoBroadcast",
            ],
            None,
        );
        assert_eq!(
            String::from_utf8_lossy(&again.stdout)
                .matches("already up to date")
                .count(),
            entries.len()
        );

        let extra = &entries[1];
        fs::remove_file(dest.join(&extra.file)).expect("drop second font");
        let add_missing = run_ps1(
            &script,
            &[
                "install",
                "-Yes",
                "-DestDir",
                &dest_s,
                "-RegistryKey",
                &reg_s,
                "-NoBroadcast",
            ],
            None,
        );
        assert!(add_missing.status.success());
        let add_out = String::from_utf8_lossy(&add_missing.stdout);
        assert!(add_out.contains("already up to date"));
        assert!(add_out.contains(&format!("install ({})", extra.file)));
        assert_eq!(
            fs::read(dest.join(&extra.file)).expect("re-add"),
            b"font-v1"
        );

        for entry in &entries {
            fs::write(stage.join(&entry.archive_path), b"font-v2").expect("v2");
        }
        let replace = run_ps1(
            &script,
            &[
                "install",
                "-Yes",
                "-DestDir",
                &dest_s,
                "-RegistryKey",
                &reg_s,
                "-NoBroadcast",
            ],
            None,
        );
        assert!(replace.status.success());
        for entry in &entries {
            assert_eq!(fs::read(dest.join(&entry.file)).expect("v2"), b"font-v2");
        }

        let other = dest.join("OtherFont.ttf");
        fs::write(&other, b"keep").expect("other");
        let set_other = ps(&format!(
            "Set-ItemProperty -LiteralPath '{reg_s}' -Name 'Other Font (TrueType)' -Value 'OtherFont.ttf' -Type String"
        ));
        assert!(set_other.status.success());

        let decline_rm = run_ps1(
            &script,
            &[
                "remove",
                "-DestDir",
                &dest_s,
                "-RegistryKey",
                &reg_s,
                "-NoBroadcast",
            ],
            Some("n\n"),
        );
        assert!(decline_rm.status.success());
        for entry in &entries {
            assert!(dest.join(&entry.file).exists());
        }

        let remove = run_ps1(
            &script,
            &[
                "remove",
                "-Yes",
                "-DestDir",
                &dest_s,
                "-RegistryKey",
                &reg_s,
                "-NoBroadcast",
            ],
            None,
        );
        assert!(remove.status.success());
        for entry in &entries {
            assert!(!dest.join(&entry.file).exists());
            assert!(!reg_has(&reg_s, &entry.registry_name));
        }
        assert!(other.exists());
        assert!(reg_has(&reg_s, "Other Font (TrueType)"));
    }

    #[test]
    fn ps1_unloads_reloads_and_reports_locked_font() {
        let guard = temp_dir("ps1-gdi");
        let reg = RegGuard::new("gdi");
        let (stage, dest) = (guard.0.join("stage"), guard.0.join("dest"));
        let script = stage.join("fonts.ps1");
        let (dest_s, reg_s) = (dest.to_string_lossy().into_owned(), reg.0.clone());
        let entries = font_manifest().expect("embedded manifest");
        stage_archive(&stage, b"font-v1");

        let run_stub = |action: &str| {
            let cmd = format!(
                "Add-Type -TypeDefinition 'using System; using System.Collections.Generic; public static class OxysolFontNative {{ public static List<string> Calls = new List<string>(); public static int AddFontResource(string p) {{ Calls.Add(\"Add:\" + System.IO.Path.GetFileName(p)); return 1; }} public static bool RemoveFontResource(string p) {{ Calls.Add(\"Remove:\" + System.IO.Path.GetFileName(p)); return true; }} public static IntPtr SendMessageTimeout(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, out IntPtr r) {{ Calls.Add(\"Broadcast\"); r = IntPtr.Zero; return new IntPtr(1); }} }}'; & '{}' {action} -Yes -DestDir '{dest_s}' -RegistryKey '{reg_s}'; $code = $LASTEXITCODE; Write-Output ('CALLS=' + ([OxysolFontNative]::Calls -join ',')); exit $code",
                script.to_string_lossy()
            );
            ps(&cmd)
        };

        let first = run_stub("install");
        assert!(first.status.success());
        let first_out = String::from_utf8_lossy(&first.stdout);
        for entry in &entries {
            assert!(first_out.contains(&format!("Add:{}", entry.file)));
        }
        assert!(first_out.trim_end().ends_with(",Broadcast"));
        assert_eq!(first_out.matches("Broadcast").count(), 1);

        for entry in &entries {
            fs::write(stage.join(&entry.archive_path), b"font-v2").expect("v2");
        }
        let update = run_stub("install");
        assert!(update.status.success());
        let update_out = String::from_utf8_lossy(&update.stdout);
        for entry in &entries {
            assert!(update_out.contains(&format!("Remove:{},Add:{}", entry.file, entry.file)));
        }
        assert_eq!(update_out.matches("Broadcast").count(), 1);

        let locked = &entries[0];
        let installed = dest.join(&locked.file);
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(false)
            .share_mode(1)
            .open(&installed)
            .expect("lock for write");
        for entry in &entries {
            fs::write(stage.join(&entry.archive_path), b"font-v3").expect("v3");
        }
        let failed_update = run_stub("install");
        assert!(!failed_update.status.success());
        let fu_out = String::from_utf8_lossy(&failed_update.stdout);
        assert!(fu_out.contains("in use"));
        assert!(fu_out.contains(&format!("Remove:{},Add:{}", locked.file, locked.file)));
        assert_eq!(fs::read(&installed).expect("locked v2"), b"font-v2");
        for entry in &entries[1..] {
            assert_eq!(fs::read(dest.join(&entry.file)).expect("v3"), b"font-v3");
        }

        let failed_remove = run_stub("remove");
        assert!(!failed_remove.status.success());
        let fr_out = String::from_utf8_lossy(&failed_remove.stdout);
        assert!(fr_out.contains("signing out") || fr_out.contains("Signing out"));
        assert!(fr_out.contains(&format!("Remove:{},Add:{}", locked.file, locked.file)));
        assert!(installed.exists());
        assert!(reg_has(&reg_s, &locked.registry_name));
        for entry in &entries[1..] {
            assert!(!dest.join(&entry.file).exists());
            assert!(!reg_has(&reg_s, &entry.registry_name));
        }
        drop(lock);
    }
}

#[test]
fn sh_syntax_install_replace_decline_and_remove() {
    let Some(sh) = find_sh() else {
        return;
    };
    let guard = temp_dir("sh-flow");
    let (stage, dest) = (guard.0.join("stage"), guard.0.join("dest").join("oxysol"));
    let script = stage.join("fonts.sh");
    let dest_s = dest.to_string_lossy().replace('\\', "/");
    let entries = font_manifest().expect("embedded manifest");
    stage_archive(&stage, b"font-v1");

    assert!(
        Command::new(&sh)
            .arg("-n")
            .arg(&script)
            .status()
            .expect("sh -n")
            .success()
    );

    let run = |args: &[&str], stdin: Option<&str>| {
        let mut cmd = Command::new(&sh);
        cmd.arg(&script).args(args);
        run_with_stdin(cmd, stdin)
    };

    let decline = run(&["install", "--dest", &dest_s, "--no-cache"], Some("n\n"));
    assert!(decline.status.success());
    let decline_out = String::from_utf8_lossy(&decline.stdout);
    assert_eq!(decline_out.matches("Proceed? [y/N]:").count(), 1);
    for entry in &entries {
        assert!(decline_out.contains(&entry.family));
        assert!(!dest.join(&entry.file).exists());
    }

    assert!(
        run(&["install", "--yes", "--dest", &dest_s, "--no-cache"], None)
            .status
            .success()
    );
    for entry in &entries {
        assert_eq!(fs::read(dest.join(&entry.file)).expect("v1"), b"font-v1");
    }

    let again = run(&["install", "--yes", "--dest", &dest_s, "--no-cache"], None);
    assert_eq!(
        String::from_utf8_lossy(&again.stdout)
            .matches("already up to date")
            .count(),
        entries.len()
    );

    let extra = &entries[1];
    fs::remove_file(dest.join(&extra.file)).expect("drop second font");
    let add_missing = run(&["install", "--yes", "--dest", &dest_s, "--no-cache"], None);
    assert!(add_missing.status.success());
    let add_out = String::from_utf8_lossy(&add_missing.stdout);
    assert!(add_out.contains("already up to date"));
    assert!(add_out.contains(&format!("install ({})", extra.file)));
    assert_eq!(
        fs::read(dest.join(&extra.file)).expect("re-add"),
        b"font-v1"
    );

    for entry in &entries {
        fs::write(stage.join(&entry.archive_path), b"font-v2").expect("v2");
    }
    assert!(
        run(&["install", "--yes", "--dest", &dest_s, "--no-cache"], None)
            .status
            .success()
    );
    for entry in &entries {
        assert_eq!(fs::read(dest.join(&entry.file)).expect("v2"), b"font-v2");
    }

    let other = dest.join("OtherFont.ttf");
    fs::write(&other, b"keep").expect("other");
    let decline_rm = run(&["remove", "--dest", &dest_s, "--no-cache"], Some("n\n"));
    assert!(decline_rm.status.success());
    assert_eq!(
        String::from_utf8_lossy(&decline_rm.stdout)
            .matches("Proceed? [y/N]:")
            .count(),
        1
    );
    for entry in &entries {
        assert!(dest.join(&entry.file).exists());
    }

    assert!(
        run(&["remove", "--yes", "--dest", &dest_s, "--no-cache"], None)
            .status
            .success()
    );
    for entry in &entries {
        assert!(!dest.join(&entry.file).exists());
    }
    assert!(other.exists());
}
