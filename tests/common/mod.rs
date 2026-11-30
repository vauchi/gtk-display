// SPDX-FileCopyrightText: 2026 Mattia Egloff <mattia.egloff@pm.me>
// SPDX-License-Identifier: GPL-3.0-or-later

pub fn presentation_tokens() -> vauchi_contract::PresentationTokens {
    let fixture: serde_json::Value =
        serde_json::from_str(vauchi_contract::fixtures::presentation_contract_v1_json()).unwrap();
    serde_json::from_value(
        fixture["initial_commands"][0]["ReplaceSurface"]["surface"]["tokens"].clone(),
    )
    .unwrap()
}

/// Whether a test that needs `tool` should run: `Ok(true)` when the tool
/// is there, `Ok(false)` when it is missing on a developer's machine (the
/// test may skip), and an error when it is missing on CI, where a skipped
/// test reads as a passed one (vauchi/private#203).
#[allow(dead_code)]
pub fn tool_or_skip(tool: &str, on_ci: bool) -> Result<bool, String> {
    let found = std::process::Command::new("sh")
        .args(["-c", &format!("command -v {tool}")])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);
    match (found, on_ci) {
        (true, _) => Ok(true),
        (false, false) => Ok(false),
        (false, true) => Err(format!("{tool} is required on CI and was not found")),
    }
}
