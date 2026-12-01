//! Environment parsing runs in child processes, without mutating shared test state.

use spatie_ray::{Config, ConfigError, Error};
use std::process::Command;

#[test]
fn environment_settings_return_typed_errors() {
    for (variable, value, expected) in [
        ("RAY_PORT", "0", "port"),
        ("RAY_PORT", "65536", "port"),
        ("RAY_PORT", "not a port", "port"),
        ("RAY_ENABLED", "yes", "boolean"),
        ("RAY_ALWAYS_SEND_RAW_VALUES", "no", "raw"),
        ("RAY_PORT", "65535", "valid"),
        ("RAY_ENABLED", "false", "disabled"),
    ] {
        let mut child = Command::new(std::env::current_exe().unwrap());
        for key in [
            "RAY_HOST",
            "RAY_PORT",
            "RAY_ENABLED",
            "RAY_PROJECT_NAME",
            "RAY_REMOTE_PATH",
            "RAY_LOCAL_PATH",
            "RAY_ALWAYS_SEND_RAW_VALUES",
        ] {
            child.env_remove(key);
        }
        let output = child
            .args(["--exact", "check_environment_in_child", "--nocapture"])
            .env(variable, value)
            .env("SPATIE_RAY_CONFIG_EXPECTED", expected)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{variable}={value}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
}

#[test]
fn check_environment_in_child() {
    let Ok(expected) = std::env::var("SPATIE_RAY_CONFIG_EXPECTED") else {
        return;
    };
    let config = Config::from_env();
    match expected.as_str() {
        "port" => assert!(matches!(
            config,
            Err(Error::Config(ConfigError::InvalidPort))
        )),
        "boolean" | "raw" => {
            let variable = if expected == "raw" {
                "RAY_ALWAYS_SEND_RAW_VALUES"
            } else {
                "RAY_ENABLED"
            };
            assert!(matches!(
                config,
                Err(Error::Config(ConfigError::InvalidBoolean { variable: actual })) if actual == variable
            ));
        }
        "valid" => assert!(config.is_ok()),
        "disabled" => assert!(
            spatie_ray::Client::new(config.unwrap())
                .ray()
                .disabled()
                .unwrap()
        ),
        _ => panic!("unknown environment case: {expected}"),
    }
}
