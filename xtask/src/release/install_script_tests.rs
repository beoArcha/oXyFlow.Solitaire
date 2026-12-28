//! Isolated tests for repo-layout font helpers and `install.ps1` / `install.sh`.

use std::fs;
use std::process::Command;

use super::font_tests::{copy_sh_lf, find_sh, repo_root, run_with_stdin, stage_repo, temp_dir};

#[cfg(windows)]
#[test]
fn ps1_repo_layout_and_install_prompt() {
    use super::font_tests::windows_script::{RegGuard, ps, reg_has, run_ps1};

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
    let entries = super::name::font_manifest().expect("embedded manifest");
    assert!(run_act("install").status.success());
    for entry in &entries {
        assert_eq!(
            fs::read(dest.join(&entry.file)).expect("v1"),
            b"repo-v1",
            "expected {} installed",
            entry.file
        );
        assert!(
            reg_has(&reg_s, &entry.registry_name),
            "expected registry entry {}",
            entry.registry_name
        );
    }
    assert!(run_act("remove").status.success());
    for entry in &entries {
        assert!(
            !dest.join(&entry.file).exists(),
            "expected {} removed",
            entry.file
        );
        assert!(
            !reg_has(&reg_s, &entry.registry_name),
            "expected registry entry {} removed",
            entry.registry_name
        );
    }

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
    let entries = super::name::font_manifest().expect("embedded manifest");
    let mut install_cmd = Command::new(&sh);
    install_cmd
        .arg(&script)
        .args(["install", "--yes", "--dest", &dest_s, "--no-cache"]);
    assert!(run_with_stdin(install_cmd, None).status.success());
    for entry in &entries {
        assert_eq!(
            fs::read(dest.join(&entry.file)).expect("v1"),
            b"repo-v1",
            "expected {} installed",
            entry.file
        );
    }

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
