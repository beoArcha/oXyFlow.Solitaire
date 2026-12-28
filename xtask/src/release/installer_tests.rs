//! Static and synthetic-manifest tests for Windows, Linux, and macOS packaging.

use std::fs;
use std::process::Command;

use super::font_tests::{copy_sh_lf, find_sh, repo_root, temp_dir};
use super::name::font_manifest;

fn read_text(rel: &str) -> String {
    fs::read_to_string(repo_root().join(rel)).expect(rel)
}

#[test]
fn windows_installer_uses_font_helper_and_guards_silent_uninstall() {
    let iss = read_text("packaging/windows/oxysol.iss");
    for entry in font_manifest().expect("font manifest") {
        assert!(
            !iss.contains(&entry.file),
            "oxysol.iss must not hardcode font file `{}`",
            entry.file
        );
    }
    assert!(!iss.contains("onlyifdoesntexist"));
    assert!(!iss.contains("uninsneveruninstall"));
    assert!(iss.contains(r#"Name: "installfont""#));
    assert!(iss.contains(r#"Source: "{#StageDir}\fonts.ps1"; DestDir: "{app}""#));
    assert!(iss.contains(r#"Source: "{#StageDir}\fonts\*"; DestDir: "{app}\fonts""#));
    assert!(iss.contains("WizardIsTaskSelected('installfont')"));
    assert!(iss.contains("RunFontHelper('install', FontExitCode)"));
    assert!(iss.contains("CurUninstallStep = usUninstall"));
    assert!(iss.contains("RunFontHelper('remove', FontExitCode)"));
    assert!(iss.contains("SuppressibleMsgBox("));
    assert!(iss.contains("MB_YESNO or MB_DEFBUTTON2"));
    assert!(iss.contains("IDNO"));
    assert!(iss.contains("UninstallSilent"));
    assert!(iss.contains("{param:REMOVEFONTS|}"));

    let us_uninstall = iss
        .find("CurUninstallStep = usUninstall")
        .expect("usUninstall block");
    let us_post = iss
        .find("CurUninstallStep = usPostUninstall")
        .expect("usPostUninstall block");
    let remove_call = iss
        .find("RunFontHelper('remove', FontExitCode)")
        .expect("remove call");
    assert!(us_uninstall < remove_call && remove_call < us_post);
}

#[test]
fn linux_nfpm_template_and_scripts_follow_font_manifest() {
    let nfpm = read_text("packaging/linux/nfpm.yaml");
    let postremove = read_text("packaging/linux/postremove.sh");
    let postinstall = read_text("packaging/linux/postinstall.sh");
    let build_sh = read_text("build/linux-package.sh");

    for entry in font_manifest().expect("font manifest") {
        assert!(
            !nfpm.contains(&entry.file),
            "nfpm.yaml must not hardcode font file `{}`",
            entry.file
        );
    }
    assert!(nfpm.contains("${FONT_CONTENTS}"));
    assert!(postinstall.contains("fc-cache -f"));
    assert!(postremove.contains("fc-cache -f"));
    assert!(!postremove.contains("rm "));
    assert!(build_sh.contains("packaging/fonts/fonts.tsv"));
    assert!(build_sh.contains("${FONT_CONTENTS}"));

    let Some(sh) = find_sh() else {
        return;
    };
    let guard = temp_dir("nfpm-render");
    for rel in [
        "build/linux-package.sh",
        "build/test-linux-package.sh",
        "packaging/linux/postinstall.sh",
        "packaging/linux/postremove.sh",
    ] {
        let target = guard.0.join(rel.replace('/', "_"));
        copy_sh_lf(&repo_root().join(rel), &target);
        let status = Command::new(&sh)
            .arg("-n")
            .arg(&target)
            .status()
            .expect("sh -n");
        assert!(status.success(), "sh -n failed for {rel}");
    }

    let stage_dir = guard.0.join("stage");
    let work_dir = guard.0.join("work");
    fs::create_dir_all(work_dir.join("packaging/linux")).expect("work linux");
    fs::create_dir_all(work_dir.join("packaging/fonts")).expect("work fonts");
    let nfpm_lf = nfpm.replace('\r', "");
    fs::write(work_dir.join("packaging/linux/nfpm.yaml"), nfpm_lf).expect("write nfpm");
    fs::write(
        work_dir.join("packaging/fonts/fonts.tsv"),
        "# comment\noXySolMono-Regular.ttf\toXySol Mono\toXySol Mono (TrueType)\tassets/fonts/oXySolMono-Regular.ttf\tfonts/oXySolMono-Regular.ttf\nFakeSymbols-Regular.ttf\tFake Symbols\tFake Symbols (TrueType)\tassets/fonts/FakeSymbols-Regular.ttf\tfonts/FakeSymbols-Regular.ttf\n",
    )
    .expect("write synthetic manifest");

    let build_lf = build_sh.replace('\r', "");
    let start = build_lf
        .find("font_contents=\"$work_dir/font-contents.yaml\"")
        .expect("font_contents start");
    let end = build_lf[start..]
        .find("\n\"$nfpm_bin\" package")
        .expect("font_contents end")
        + start;
    let snippet = format!(
        "set -eu\ncd '{}'\nwork_dir='{}'\nstage='{}'\ngoarch=amd64\npkg_version=1.2.3\ntab=$(printf '\\t')\n{}\n",
        work_dir.to_string_lossy().replace('\\', "/"),
        work_dir.to_string_lossy().replace('\\', "/"),
        stage_dir.to_string_lossy().replace('\\', "/"),
        &build_lf[start..end]
    );
    let output = Command::new(&sh)
        .args(["-c", &snippet])
        .output()
        .expect("run nfpm render snippet");
    assert!(
        output.status.success(),
        "render snippet failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rendered = fs::read_to_string(work_dir.join("nfpm.yaml")).expect("rendered nfpm.yaml");
    assert!(!rendered.contains("${"));
    assert!(rendered.contains("dst: /usr/share/fonts/truetype/oxysol/oXySolMono-Regular.ttf"));
    assert!(rendered.contains("dst: /usr/share/fonts/truetype/oxysol/FakeSymbols-Regular.ttf"));
}

#[test]
fn macos_package_scripts_follow_font_manifest() {
    for rel in ["build/macos-package.sh", "build/test-macos-package.sh"] {
        let text = read_text(rel);
        for entry in font_manifest().expect("font manifest") {
            assert!(
                !text.contains(&entry.file),
                "{rel} must not hardcode font file `{}`",
                entry.file
            );
        }
        assert!(text.contains("fonts.tsv"));
    }

    let Some(sh) = find_sh() else {
        return;
    };
    let guard = temp_dir("macos-syntax");
    for rel in ["build/macos-package.sh", "build/test-macos-package.sh"] {
        let target = guard.0.join(rel.replace('/', "_"));
        copy_sh_lf(&repo_root().join(rel), &target);
        let status = Command::new(&sh)
            .arg("-n")
            .arg(&target)
            .status()
            .expect("sh -n");
        assert!(status.success(), "sh -n failed for {rel}");
    }
}

#[test]
fn release_workflow_passes_fonts_manifest_to_linux_package_test() {
    let wf = read_text(".github/workflows/release.yml");
    assert!(wf.contains("packaging/fonts/fonts.tsv:/fonts.tsv:ro"));
    assert!(wf.contains("--fonts-manifest /fonts.tsv"));
}

#[test]
fn font_notices_document_every_shipped_font_and_its_license() {
    let about = read_text("about.hbs");
    let notice = read_text("assets/fonts/NOTICE.md");
    for entry in font_manifest().expect("font manifest") {
        assert!(
            about.contains(&entry.family),
            "about.hbs must document font family `{}`",
            entry.family
        );
        assert!(
            notice.contains(&entry.family) && notice.contains(&entry.file),
            "assets/fonts/NOTICE.md must document `{}` ({})",
            entry.family,
            entry.file
        );
    }
    assert!(about.contains("fonts/OFL.txt"));
    assert!(about.contains("LICENSE"));
    assert!(about.contains("MIT"));
    assert!(about.contains("fonts/NOTICE.md"));
    assert!(notice.contains("OFL.txt"));
    assert!(notice.contains("LICENSE"));
    assert!(notice.contains("MIT License"));
}

#[test]
fn windows_test_script_covers_font_lifecycle_without_fragile_cmdlets() {
    let test_ps1 = read_text("build/test-windows-installer.ps1");
    assert!(!test_ps1.contains("Get-FileHash"));
    assert!(!test_ps1.contains("Write-Host"));
    assert!(!test_ps1.contains("[Console]::WriteLine"));
    assert!(test_ps1.contains("/REMOVEFONTS=no"));
    assert!(test_ps1.contains("/REMOVEFONTS=yes"));
    assert!(test_ps1.contains("older-font-placeholder"));
    assert!(test_ps1.contains("[System.IO.FileShare]::Read"));
    assert!(test_ps1.contains("Assert-FontsRemoved"));

    #[cfg(windows)]
    {
        for rel in [
            "build/windows-installer.ps1",
            "build/test-windows-installer.ps1",
        ] {
            let path = repo_root().join(rel);
            let cmd = format!(
                "$t = $null; $e = $null; [System.Management.Automation.Language.Parser]::ParseFile('{}', [ref]$t, [ref]$e) | Out-Null; if ($e.Count -gt 0) {{ [Console]::Error.WriteLine(($e | Out-String)); exit 1 }}",
                path.to_string_lossy()
            );
            let output = Command::new("powershell")
                .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &cmd])
                .output()
                .expect("parse powershell script");
            assert!(
                output.status.success(),
                "PowerShell parse error in {rel}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}
