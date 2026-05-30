use std::process::Command;

use serde_json::Value;

#[test]
#[ignore = "hits https://buda.im; run explicitly when checking the live public API"]
fn default_base_url_reaches_buda_public_api() {
    let health = run_buda(["health"]);
    assert_eq!(health["status"], "ok");

    let meta = run_buda(["meta"]);
    assert_eq!(meta["service"], "buda");
    assert!(meta["timestamp"].as_i64().is_some());
}

fn run_buda<const N: usize>(args: [&str; N]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_buda-cli"))
        .args(args)
        .output()
        .expect("failed to run buda-cli");

    assert!(
        output.status.success(),
        "buda-cli failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    serde_json::from_slice(&output.stdout).expect("stdout should be JSON")
}
