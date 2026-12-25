use std::process::Command;
use std::process::Output;

use json_deserializer::Object;
use json_deserializer::Value;

#[test]
fn test_released_versions() {
    let cleanup: Cleanup = Cleanup {};

    let curl_out: Output = Command::new("curl")
        .args([
            "-s",
            "-H",
            "User-Agent: Whitespace-Sifter/Compliance-Tester",
            "https://crates.io/api/v1/crates/whitespace-sifter/versions",
        ])
        .output()
        .expect("Failed to fetch versions from crates.io");

    assert!(curl_out.status.success());

    let res_json: Object = match json_deserializer::parse(&curl_out.stdout)
        .expect("Failed to parse data from crates.io")
    {
        Value::Object(res_json) => res_json,
        _ => panic!("Failed to find response root"),
    };

    let versions: &Vec<Value> = match res_json.get("versions").expect("Failed to find versions") {
        Value::Array(versions) => versions,

        _ => panic!("Failed to parse crate versions"),
    };

    let versions = versions
        .iter()
        .filter_map(|version_data| match version_data {
            Value::Object(version_data) => {
                match version_data
                    .get("yanked")
                    .expect("Failed to read version yanked attribute")
                {
                    Value::Bool(yanked) if *yanked => return None,
                    _ => (),
                };

                match version_data
                    .get("num")
                    .expect("Failed to read version number")
                {
                    Value::String(version_number) => Some(version_number),
                    _ => None,
                }
            }
            _ => None,
        });

    let cargo_new: Output = Command::new("cargo")
        .args(["new", "--lib", "compliance_tester_temp"])
        .output()
        .expect("Failed to test old versions");

    assert!(cargo_new.status.success());

    std::fs::write(
        "compliance_tester_temp/src/lib.rs",
        include_str!("tests.rs")
            .replace(
                "use crate::WhitespaceSifter;",
                "#[allow(unused_imports)] use whitespace_sifter::WhitespaceSifter;",
            )
            .as_bytes(),
    )
    .expect("Failed to inject test code");

    let mut failing_vers: Vec<&str> = vec![];

    for ver in versions.rev() {
        std::fs::write(
            "compliance_tester_temp/Cargo.toml",
            &format!(
                "
                [package]
                name = \"compliance_tester_temp\"
                version = \"0.1.0\"
                edition = \"2021\"

                [dependencies]
                whitespace-sifter = \"={ver}\"
                "
            ),
        )
        .expect("Failed to inject Cargo.toml base");

        let cargo_test: Output = Command::new("cargo")
            .arg("test")
            .current_dir(
                std::env::current_dir()
                    .expect("Failed to get current directory")
                    .join("compliance_tester_temp"),
            )
            .output()
            .expect("Failed to run cargo test");

        if !cargo_test.status.success() {
            failing_vers.push(ver);
        }
    }

    assert!(
        failing_vers.is_empty(),
        "The following versions failed: {}",
        failing_vers.join(", ")
    );

    drop(cleanup);
}

struct Cleanup {}

impl Drop for Cleanup {
    fn drop(&mut self) {
        std::fs::remove_dir_all(
            std::env::current_dir()
                .expect("Failed to get current directory")
                .join("compliance_tester_temp"),
        )
        .expect("Failed to remove compliance_tester_temp directory");
    }
}
