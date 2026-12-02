#[test]
#[cfg(not(target_os = "windows"))]
fn _0002() {
    cli_assert::command!()
        .failure()
        .code(1)
        .stdout("")
        .stderr("error: failed to spawn command, reason: No such file or directory (os error 2)\n")
        .execute();
}
