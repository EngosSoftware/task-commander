#[test]
fn _0001() {
    let message = "Hello from default task";
    #[cfg(not(target_os = "windows"))]
    let expected_stdout = format!("{message}\n");
    #[cfg(target_os = "windows")]
    let expected_stdout = format!("{message}\r\n");
    cli_assert::command!()
        .success()
        .code(0)
        .stdout(expected_stdout)
        .stderr("")
        .execute();
}
