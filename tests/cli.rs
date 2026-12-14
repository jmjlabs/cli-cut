use std::io::Write;
use assert_cmd::Command;
use tempfile::NamedTempFile;

#[test]
fn cuts_tab_and_comma_delimited_streams() {
    let mut f = NamedTempFile::new().unwrap();
    writeln!(f, "id,name,role\n1,alice,arch\n2,bob,eng").unwrap();

    Command::cargo_bin("cli-cut")
        .unwrap()
        .args(["-d,", "-f1,3", f.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout("id,role\n1,arch\n2,eng\n");
}

#[test]
fn reads_default_tab_from_stdin() {
    Command::cargo_bin("cli-cut")
        .unwrap()
        .args(["-f2"])
        .write_stdin("f0\tf1\tf2\n")
        .assert()
        .success()
        .stdout("f1\n");
}
