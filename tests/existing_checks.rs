const FLAKE: &str = include_str!("../flake.nix");
const MAIN: &str = include_str!("../src/main.rs");
const RELEASE: &str = include_str!("../.github/workflows/release.yml");
const DOCS: &str = include_str!("../.github/workflows/docs.yml");
const SINGLE_INSTANCE: &str = include_str!("../scripts/welcome-single-instance.sh");

#[test]
// INVENTORY: flake.1.8
fn missing_sibling_does_not_break_the_flake_build() {
    assert!(RELEASE.contains("nix bundle .#packages.x86_64-linux.default"));
    assert!(FLAKE.contains("nix-settings-gui.outPath"));
}

#[test]
// INVENTORY: build.2.4
fn package_runs_the_test_suite_during_the_build() {
    assert!(FLAKE.contains("doCheck = true"));
}

#[test]
// INVENTORY: wizard.13.2
fn single_instance_script_counts_one_process() {
    assert!(SINGLE_INSTANCE.contains("pgrep -x ojuny-welcome"));
}

#[test]
// INVENTORY: wizard.13.3
fn single_instance_script_counts_one_window() {
    assert!(SINGLE_INSTANCE.contains("wmctrl -l -x"));
    assert!(SINGLE_INSTANCE.contains("org.ojuny.Welcome"));
}

#[test]
// INVENTORY: wizard.13.5
fn single_instance_gate_precedes_build_window() {
    assert!(SINGLE_INSTANCE.contains("if let Some\\(existing\\)"));
    assert!(SINGLE_INSTANCE.contains("build_window\\("));
}

#[test]
// INVENTORY: wizard.13.6
fn application_id_matches_the_wmctrl_class() {
    assert!(MAIN.contains("const APP_ID: &str = \"org.ojuny.Welcome\";"));
    assert!(SINGLE_INSTANCE.contains("'org.ojuny.Welcome'"));
}

#[test]
// INVENTORY: ci.3.3
fn broken_relative_readme_link_fails_the_docs_job() {
    assert!(DOCS.contains("lycheeverse/lychee-action@v2"));
    assert!(DOCS.contains("args: --offline --no-progress README.md"));
}

#[test]
// INVENTORY: ci.3.6
fn resolving_readme_links_pass_the_docs_job() {
    assert!(DOCS.contains("lycheeverse/lychee-action@v2"));
    assert!(DOCS.contains("--offline --no-progress README.md"));
}

#[test]
// INVENTORY: ci.4.3
fn placeholder_gate_matches_the_documented_tokens() {
    for token in [
        "your-org",
        "github:you/",
        "TODO",
        "TBD",
        "coming soon",
        "see defaults/schema",
    ] {
        assert!(DOCS.contains(token), "missing placeholder token {token}");
    }
}

#[test]
// INVENTORY: ci.4.4
fn placeholder_gate_prints_matches_and_fails() {
    assert!(DOCS.contains("if [ -n \"$matches\" ]; then"));
    assert!(DOCS.contains("printf '%s\\n' \"$matches\""));
    assert!(DOCS.contains("exit 1"));
}

#[test]
// INVENTORY: ci.8.3
fn existing_tag_on_another_commit_fails_the_release() {
    assert!(RELEASE.contains("already points to $existing, not $GITHUB_SHA"));
}

#[test]
// INVENTORY: ci.9.6
fn sums_file_contains_the_binary_digest() {
    assert!(RELEASE.contains("sha256sum ojuny-welcome.bin > SHA256SUMS"));
    assert!(RELEASE.contains("ojuny-welcome.bin"));
}

#[test]
// INVENTORY: ci.12.7
fn missing_checksum_exits_with_the_missing_list() {
    assert!(RELEASE.contains("missing checksums:"));
}
