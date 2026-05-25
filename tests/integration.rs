use std::io::Write;
use std::process::{Command, Stdio};

const MOCK_DIFF: &str = r#"diff --git a/src/a.rs b/src/a.rs
index 1111111..2222222 100644
--- a/src/a.rs
+++ b/src/a.rs
@@ -1,12 +1,12 @@
 ctx-a-1
 ctx-a-2
 ctx-a-3
 ctx-a-4
 ctx-a-5
 ctx-a-6
-removed-a
+added-a
 ctx-a-7
 ctx-a-8
 ctx-a-9
 ctx-a-10
 ctx-a-11
 ctx-a-12
diff --git a/src/b.rs b/src/b.rs
index 3333333..4444444 100644
--- a/src/b.rs
+++ b/src/b.rs
@@ -1,8 +1,8 @@
 ctx-b-1
 ctx-b-2
 ctx-b-3
 ctx-b-4
-removed-b
+added-b
 ctx-b-5
 ctx-b-6
 ctx-b-7
 ctx-b-8
diff --git a/src/c.rs b/src/c.rs
index 5555555..6666666 100644
--- a/src/c.rs
+++ b/src/c.rs
@@ -1,6 +1,6 @@
 ctx-c-1
 ctx-c-2
 ctx-c-3
-removed-c
+added-c
 ctx-c-4
 ctx-c-5
 ctx-c-6
"#;

fn run_stdin(args: &[&str], input: &str) -> (String, bool) {
    let bin = env!("CARGO_BIN_EXE_tinydiff");
    let mut child = Command::new(bin)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn tinydiff");
    child.stdin.as_mut().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.success(),
    )
}

#[test]
fn renders_file_headers_and_collapsed_context_default() {
    let (out, ok) = run_stdin(&["--no-color"], MOCK_DIFF);
    assert!(ok, "tinydiff failed: {out}");
    assert!(out.contains("── src/a.rs ──"), "missing a.rs header:\n{out}");
    assert!(out.contains("── src/b.rs ──"), "missing b.rs header:\n{out}");
    assert!(out.contains("── src/c.rs ──"), "missing c.rs header:\n{out}");
    assert!(out.contains("-removed-a"), "missing removal in a:\n{out}");
    assert!(out.contains("+added-a"), "missing addition in a:\n{out}");
    assert!(!out.contains("ctx-a-1"), "ctx-a-1 should be collapsed:\n{out}");
    assert!(out.contains("ctx-a-6"), "ctx-a-6 should remain (1 line context):\n{out}");
    assert!(out.contains("ctx-a-7"), "ctx-a-7 should remain:\n{out}");
    assert!(!out.contains("ctx-a-8"), "ctx-a-8 should be collapsed:\n{out}");
}

#[test]
fn collapse_zero_keeps_only_changed_lines() {
    let (out, ok) = run_stdin(&["--no-color", "--collapse", "0"], MOCK_DIFF);
    assert!(ok);
    assert!(out.contains("-removed-b"));
    assert!(out.contains("+added-b"));
    assert!(!out.contains("ctx-b-3"));
    assert!(!out.contains("ctx-b-5"));
}

#[test]
fn files_only_lists_paths() {
    let (out, ok) = run_stdin(&["--files-only"], MOCK_DIFF);
    assert!(ok);
    assert_eq!(
        out,
        "src/a.rs\nsrc/b.rs\nsrc/c.rs\n"
    );
}
