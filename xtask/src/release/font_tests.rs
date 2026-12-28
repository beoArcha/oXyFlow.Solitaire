//! Isolated tests for the shared font list and `fonts.ps1` / `fonts.sh`.
//!
//! Tests run only in temporary directories and, on Windows, a unique test-only
//! registry key under `HKCU:\Software\oXySol-FontTest-*`. Real user fonts and
//! the Windows Fonts key/GDI font table are never touched.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use super::TempPathGuard;
use super::name::{
    FONT_MANIFEST_PATH, UNIX_FONT_SCRIPT, WINDOWS_FONT_SCRIPT, font_manifest, parse_font_manifest,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn temp_dir(label: &str) -> TempPathGuard {
    let dir = std::env::temp_dir().join(format!("oxysol-font-test-{label}-{}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("clear temp dir");
    }
    fs::create_dir_all(&dir).expect("create temp dir");
    TempPathGuard(dir)
}

fn copy_sh_lf(src: &Path, dst: &Path) {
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
    fs::write(fonts_dir.join("oXySolMono-Regular.ttf"), font_bytes).expect("write font");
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

fn stage_repo(root: &Path, font_bytes: &[u8]) {
    let (pkg_dir, assets_dir) = (root.join("packaging/fonts"), root.join("assets/fonts"));
    fs::create_dir_all(&pkg_dir).expect("create packaging/fonts");
    fs::create_dir_all(&assets_dir).expect("create assets/fonts");
    fs::copy(
        repo_root().join(FONT_MANIFEST_PATH),
        pkg_dir.join("fonts.tsv"),
    )
    .expect("manifest");
    fs::write(assets_dir.join("oXySolMono-Regular.ttf"), font_bytes).expect("write font");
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

fn find_sh() -> Option<PathBuf> {
    if cfg!(windows) {
        let git_sh = PathBuf::from(r"C:\Program Files\Git\bin\sh.exe");
        git_sh.is_file().then_some(git_sh)
    } else {
        Some(PathBuf::from("sh"))
    }
}

fn run_with_stdin(mut cmd: Command, stdin_text: Option<&str>) -> Output {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    if stdin_text.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut child = cmd.spawn().expect("spawn process");
    if let Some(text) = stdin_text {
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(text.as_bytes())
            .expect("write stdin");
    }
    child.wait_with_output().expect("wait process")
}

#[test]
fn font_manifest_lists_existing_files_and_rejects_bad_rows() {
    let root = repo_root();
    let entries = font_manifest().expect("embedded manifest");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].file, "oXySolMono-Regular.ttf");
    assert!(root.join(&entries[0].source).is_file());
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
mod windows_script {
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;

    struct RegGuard(String);

    impl RegGuard {
        fn new(label: &str) -> Self {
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

    fn ps(command: &str) -> Output {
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

    fn run_ps1(script: &Path, args: &[&str], stdin: Option<&str>) -> Output {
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

    fn reg_has(key: &str, name: &str) -> bool {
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
        assert!(!dest.join("oXySolMono-Regular.ttf").exists());
        assert!(!reg_has(&reg_s, "oXySol Mono (TrueType)"));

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
        assert_eq!(
            fs::read(dest.join("oXySolMono-Regular.ttf")).expect("v1"),
            b"font-v1"
        );
        assert!(reg_has(&reg_s, "oXySol Mono (TrueType)"));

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
        assert!(String::from_utf8_lossy(&again.stdout).contains("already up to date"));

        fs::write(stage.join("fonts/oXySolMono-Regular.ttf"), b"font-v2").expect("v2");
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
        assert_eq!(
            fs::read(dest.join("oXySolMono-Regular.ttf")).expect("v2"),
            b"font-v2"
        );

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
        assert!(dest.join("oXySolMono-Regular.ttf").exists());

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
        assert!(!dest.join("oXySolMono-Regular.ttf").exists());
        assert!(!reg_has(&reg_s, "oXySol Mono (TrueType)"));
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
        assert!(
            String::from_utf8_lossy(&first.stdout)
                .contains("CALLS=Add:oXySolMono-Regular.ttf,Broadcast")
        );

        fs::write(stage.join("fonts/oXySolMono-Regular.ttf"), b"font-v2").expect("v2");
        let update = run_stub("install");
        assert!(update.status.success());
        assert!(
            String::from_utf8_lossy(&update.stdout).contains(
                "CALLS=Remove:oXySolMono-Regular.ttf,Add:oXySolMono-Regular.ttf,Broadcast"
            )
        );

        let installed = dest.join("oXySolMono-Regular.ttf");
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(false)
            .share_mode(1)
            .open(&installed)
            .expect("lock for write");
        fs::write(stage.join("fonts/oXySolMono-Regular.ttf"), b"font-v3").expect("v3");
        let failed_update = run_stub("install");
        assert!(!failed_update.status.success());
        let fu_out = String::from_utf8_lossy(&failed_update.stdout);
        assert!(fu_out.contains("in use"));
        assert!(fu_out.contains("CALLS=Remove:oXySolMono-Regular.ttf,Add:oXySolMono-Regular.ttf"));

        let failed_remove = run_stub("remove");
        assert!(!failed_remove.status.success());
        let fr_out = String::from_utf8_lossy(&failed_remove.stdout);
        assert!(fr_out.contains("signing out") || fr_out.contains("Signing out"));
        assert!(fr_out.contains("CALLS=Remove:oXySolMono-Regular.ttf,Add:oXySolMono-Regular.ttf"));
        assert!(installed.exists());
        assert!(reg_has(&reg_s, "oXySol Mono (TrueType)"));
        drop(lock);
    }

    #[test]
    fn ps1_repo_layout_and_install_prompt() {
        let guard = temp_dir("ps1-repo");
        let reg = RegGuard::new("repo");
        let (stage, dest) = (guard.0.join("repo"), guard.0.join("dest"));
        let script = stage.join("packaging/fonts/fonts.ps1");
        let (dest_s, reg_s) = (dest.to_string_lossy().into_owned(), reg.0.clone());
        stage_repo(&stage, b"repo-v1");

        let run_act = |act: &str| {
            run_ps1(
                &script,
                &[
                    act,
                    "-Yes",
                    "-DestDir",
                    &dest_s,
                    "-RegistryKey",
                    &reg_s,
                    "-NoBroadcast",
                ],
                None,
            )
        };
        assert!(run_act("install").status.success());
        assert_eq!(
            fs::read(dest.join("oXySolMono-Regular.ttf")).expect("v1"),
            b"repo-v1"
        );
        assert!(reg_has(&reg_s, "oXySol Mono (TrueType)"));
        assert!(run_act("remove").status.success());
        assert!(!dest.join("oXySolMono-Regular.ttf").exists());

        let install_ps1 = repo_root().join("build/install.ps1");
        let help = run_ps1(&install_ps1, &["--help"], None);
        assert!(help.status.success());
        assert!(String::from_utf8_lossy(&help.stdout).contains("oXySol fonts"));

        let stub_dir = guard.0.join("stub-src");
        fs::create_dir_all(stub_dir.join("packaging/fonts")).expect("stub pkg");
        let record = guard.0.join("calls.txt");
        let stub_script = format!(
            "[IO.File]::AppendAllText('{}', ($args -join ' ') + \"`n\"); if ($env:FAIL_FONT -eq '1') {{ exit 1 }}",
            record.display()
        );
        fs::write(stub_dir.join("packaging/fonts/fonts.ps1"), stub_script).expect("write stub");
        let (install_s, stub_s) = (install_ps1.to_string_lossy(), stub_dir.to_string_lossy());
        let empty_s = guard.0.join("empty-src").to_string_lossy().into_owned();
        let harness = |interactive: bool, reply: &str, src: &str, fail: bool| {
            let (flag, fail_env) = (
                if interactive { "$true" } else { "$false" },
                if fail { "1" } else { "0" },
            );
            let cmd = format!(
                "$t = $null; $e = $null; $ast = [System.Management.Automation.Language.Parser]::ParseFile('{install_s}', [ref]$t, [ref]$e); if ($e.Count -gt 0) {{ throw ($e | Out-String) }}; $defs = $ast.FindAll({{ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] }}, $true) | ForEach-Object {{ $_.Extent.Text }}; Invoke-Expression ($defs -join \"`n\"); function Test-Interactive {{ {flag} }}; function Read-Host {{ param([string]$Prompt) return '{reply}' }}; $env:FAIL_FONT = '{fail_env}'; Invoke-OptionalFontInstall -SourceDir '{src}'"
            );
            ps(&cmd)
        };

        assert!(harness(false, "y", &stub_s, false).status.success());
        assert!(!record.exists());
        let missing = harness(true, "y", &empty_s, false);
        assert!(missing.status.success());
        assert!(String::from_utf8_lossy(&missing.stdout).contains("not found"));
        for ans in ["n", ""] {
            assert!(harness(true, ans, &stub_s, false).status.success());
            assert!(!record.exists());
        }
        assert!(harness(true, "yes", &stub_s, false).status.success());
        assert_eq!(
            fs::read_to_string(&record).expect("calls").trim(),
            "install -Yes"
        );
        let failed = harness(true, "y", &stub_s, true);
        assert!(failed.status.success());
        assert!(
            String::from_utf8_lossy(&failed.stderr)
                .contains("oXySol itself was installed successfully")
        );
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

    assert!(
        run(&["install", "--dest", &dest_s, "--no-cache"], Some("n\n"))
            .status
            .success()
    );
    assert!(!dest.join("oXySolMono-Regular.ttf").exists());

    assert!(
        run(&["install", "--yes", "--dest", &dest_s, "--no-cache"], None)
            .status
            .success()
    );
    assert_eq!(
        fs::read(dest.join("oXySolMono-Regular.ttf")).expect("v1"),
        b"font-v1"
    );

    let again = run(&["install", "--yes", "--dest", &dest_s, "--no-cache"], None);
    assert!(String::from_utf8_lossy(&again.stdout).contains("already up to date"));

    fs::write(stage.join("fonts/oXySolMono-Regular.ttf"), b"font-v2").expect("v2");
    assert!(
        run(&["install", "--yes", "--dest", &dest_s, "--no-cache"], None)
            .status
            .success()
    );
    assert_eq!(
        fs::read(dest.join("oXySolMono-Regular.ttf")).expect("v2"),
        b"font-v2"
    );

    let other = dest.join("OtherFont.ttf");
    fs::write(&other, b"keep").expect("other");
    assert!(
        run(&["remove", "--dest", &dest_s, "--no-cache"], Some("n\n"))
            .status
            .success()
    );
    assert!(dest.join("oXySolMono-Regular.ttf").exists());

    assert!(
        run(&["remove", "--yes", "--dest", &dest_s, "--no-cache"], None)
            .status
            .success()
    );
    assert!(!dest.join("oXySolMono-Regular.ttf").exists());
    assert!(other.exists());
}

#[test]
fn sh_repo_layout_and_install_prompt() {
    let Some(sh) = find_sh() else {
        return;
    };
    let guard = temp_dir("sh-repo");
    let (stage, dest) = (guard.0.join("repo"), guard.0.join("dest/oxysol"));
    let script = stage.join("packaging/fonts/fonts.sh");
    let dest_s = dest.to_string_lossy().replace('\\', "/");
    stage_repo(&stage, b"repo-v1");

    assert!(
        Command::new(&sh)
            .arg("-n")
            .arg(&script)
            .status()
            .expect("sh -n")
            .success()
    );
    let mut install_cmd = Command::new(&sh);
    install_cmd
        .arg(&script)
        .args(["install", "--yes", "--dest", &dest_s, "--no-cache"]);
    assert!(run_with_stdin(install_cmd, None).status.success());
    assert_eq!(
        fs::read(dest.join("oXySolMono-Regular.ttf")).expect("v1"),
        b"repo-v1"
    );

    let lib_raw = guard.0.join("install-lf.sh");
    copy_sh_lf(&repo_root().join("build/install.sh"), &lib_raw);
    let raw = fs::read_to_string(&lib_raw).expect("read install.sh");
    let lib_sh = guard.0.join("install-lib.sh");
    fs::write(
        &lib_sh,
        raw.trim_end()
            .strip_suffix("main \"$@\"")
            .expect("trailing main"),
    )
    .expect("lib");
    assert!(
        Command::new(&sh)
            .arg("-n")
            .arg(&lib_sh)
            .status()
            .expect("sh -n lib")
            .success()
    );

    let stub_src = guard.0.join("stub-src");
    fs::create_dir_all(stub_src.join("packaging/fonts")).expect("stub pkg");
    let record = guard.0.join("calls.txt");
    let (rec_s, stub_s) = (
        record.to_string_lossy().replace('\\', "/"),
        stub_src.to_string_lossy().replace('\\', "/"),
    );
    let (lib_s, empty_s) = (
        lib_sh.to_string_lossy().replace('\\', "/"),
        guard.0.join("empty").to_string_lossy().replace('\\', "/"),
    );
    fs::write(
        stub_src.join("packaging/fonts/fonts.sh"),
        format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{rec_s}'\n[ \"${{FAIL_FONT:-0}}\" = \"1\" ] && exit 1\nexit 0\n"),
    )
    .expect("write stub");

    let run_case = |interactive: bool, reply: &str, src: &str, fail: bool| {
        let (inter, fail_v) = (
            if interactive { "0" } else { "1" },
            if fail { "1" } else { "0" },
        );
        let snippet = format!(
            ". '{lib_s}'\nis_interactive() {{ return {inter}; }}\nFAIL_FONT={fail_v} maybe_install_fonts '{src}'\n"
        );
        let mut cmd = Command::new(&sh);
        cmd.args(["-c", &snippet]);
        run_with_stdin(cmd, Some(reply))
    };

    assert!(run_case(false, "y\n", &stub_s, false).status.success());
    assert!(!record.exists());
    let missing = run_case(true, "y\n", &empty_s, false);
    assert!(missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stdout).contains("not found"));
    for ans in ["n\n", "\n"] {
        assert!(run_case(true, ans, &stub_s, false).status.success());
        assert!(!record.exists());
    }
    assert!(run_case(true, "Yes\n", &stub_s, false).status.success());
    assert_eq!(
        fs::read_to_string(&record).expect("calls").trim(),
        "install --yes"
    );
    let failed = run_case(true, "y\n", &stub_s, true);
    assert!(failed.status.success());
    assert!(
        String::from_utf8_lossy(&failed.stderr)
            .contains("oXySol itself was installed successfully")
    );
}
